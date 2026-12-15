//! Raw disks on Windows only accept reads and writes of whole sectors at sector-aligned
//! offsets. [`AlignedTarget`] lets the engine write byte streams of any length: it keeps the
//! sector being filled in memory and writes it whole, reading it first when a write starts in
//! the middle of one so the neighbouring bytes survive.
//!
//! The raw disk is opened unbuffered (`FILE_FLAG_NO_BUFFERING`, so a Verification reads the
//! hardware), which also demands that the memory handed to it is sector aligned: every
//! transfer therefore goes through buffers [`AlignedBuf`] aligns.

use std::io::{self, Read, Seek, SeekFrom, Write};

use super::DriveTarget;

/// Whole sectors are copied to the Drive this many bytes at a time.
const STAGING: usize = 4 * 1024 * 1024;

/// A zero-filled byte buffer whose first byte sits at a multiple of `align` in memory.
struct AlignedBuf {
    raw: Vec<u8>,
    start: usize,
    len: usize,
    align: usize,
}

impl AlignedBuf {
    fn new(len: usize, align: usize) -> Self {
        let raw = vec![0; len + align];
        let start = raw.as_ptr().align_offset(align);

        Self {
            raw,
            start,
            len,
            align,
        }
    }

    /// A buffer of at least `len` bytes, reusing this one when it is big enough.
    fn ensure(&mut self, len: usize) {
        if len > self.len {
            *self = Self::new(len, self.align);
        }
    }

    fn bytes(&mut self, len: usize) -> &mut [u8] {
        &mut self.raw[self.start..self.start + len]
    }

    fn fill(&mut self, value: u8) {
        let len = self.len;
        self.bytes(len).fill(value);
    }
}

/// A [`DriveTarget`] over an inner target that insists on aligned I/O.
pub struct AlignedTarget<T: DriveTarget> {
    inner: T,
    sector: usize,
    size: u64,
    pos: u64,
    /// The sector at `base`, valid when `loaded`.
    buffer: AlignedBuf,
    /// Where whole sectors are staged on their way to or from the Drive.
    staging: AlignedBuf,
    base: u64,
    loaded: bool,
    dirty: bool,
}

impl<T: DriveTarget> AlignedTarget<T> {
    /// `sector` is the alignment, `size` the capacity of the Drive in bytes.
    pub fn new(inner: T, sector: usize, size: u64) -> Self {
        assert!(sector > 0);

        Self {
            inner,
            sector,
            size,
            pos: 0,
            buffer: AlignedBuf::new(sector, sector),
            staging: AlignedBuf::new(sector, sector),
            base: 0,
            loaded: false,
            dirty: false,
        }
    }

    fn sector_len(&self) -> u64 {
        self.sector as u64
    }

    /// Writes the buffered sector back, whole.
    fn flush_sector(&mut self) -> io::Result<()> {
        if self.loaded && self.dirty {
            self.inner.seek(SeekFrom::Start(self.base))?;
            let sector = self.sector;
            self.inner.write_all(self.buffer.bytes(sector))?;
            self.dirty = false;
        }

        Ok(())
    }

    /// Makes the buffer hold the sector at `base`, as it is on the Drive.
    fn load(&mut self, base: u64) -> io::Result<()> {
        if self.loaded && self.base == base {
            return Ok(());
        }
        self.flush_sector()?;
        self.buffer.fill(0);
        self.inner.seek(SeekFrom::Start(base))?;
        let sector = self.sector;
        let buffer = self.buffer.bytes(sector);
        let mut filled = 0;
        while filled < sector {
            match self.inner.read(&mut buffer[filled..])? {
                0 => break,
                n => filled += n,
            }
        }
        self.base = base;
        self.loaded = true;

        Ok(())
    }
}

impl<T: DriveTarget> Write for AlignedTarget<T> {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let sector = self.sector_len();
        let mut rest = data;
        while !rest.is_empty() {
            let offset = self.pos % sector;
            if offset == 0 && rest.len() >= self.sector {
                // Whole sectors: straight through.
                let whole = rest.len() - rest.len() % self.sector;
                self.flush_sector()?;
                self.loaded = false;
                self.inner.seek(SeekFrom::Start(self.pos))?;
                self.staging.ensure(whole.min(STAGING));
                for piece in rest[..whole].chunks(STAGING) {
                    let staged = self.staging.bytes(piece.len());
                    staged.copy_from_slice(piece);
                    self.inner.write_all(staged)?;
                }
                self.pos += whole as u64;
                rest = &rest[whole..];
                continue;
            }
            self.load(self.pos - offset)?;
            let count = rest.len().min(self.sector - offset as usize);
            let whole_sector = self.sector;
            self.buffer.bytes(whole_sector)[offset as usize..offset as usize + count]
                .copy_from_slice(&rest[..count]);
            self.dirty = true;
            self.pos += count as u64;
            rest = &rest[count..];
            if self.pos.is_multiple_of(sector) {
                self.flush_sector()?;
            }
        }

        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.flush_sector()
    }
}

impl<T: DriveTarget> Read for AlignedTarget<T> {
    fn read(&mut self, out: &mut [u8]) -> io::Result<usize> {
        self.flush_sector()?;
        self.loaded = false;
        if out.is_empty() || self.pos >= self.size {
            return Ok(0);
        }
        let sector = self.sector_len();
        let offset = (self.pos % sector) as usize;
        let wanted = out.len().min((self.size - self.pos) as usize);
        let span = (offset + wanted).div_ceil(self.sector) * self.sector;
        self.staging.ensure(span);
        self.inner.seek(SeekFrom::Start(self.pos - offset as u64))?;
        let block = self.staging.bytes(span);
        let mut filled = 0;
        while filled < span {
            match self.inner.read(&mut block[filled..])? {
                0 => break,
                n => filled += n,
            }
        }
        let available = filled.saturating_sub(offset).min(wanted);
        out[..available].copy_from_slice(&block[offset..offset + available]);
        self.pos += available as u64;

        Ok(available)
    }
}

impl<T: DriveTarget> Seek for AlignedTarget<T> {
    fn seek(&mut self, target: SeekFrom) -> io::Result<u64> {
        self.flush_sector()?;
        let new = match target {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::Current(d) => self.pos.checked_add_signed(d),
            SeekFrom::End(d) => self.size.checked_add_signed(d),
        }
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "seek before the start"))?;
        self.pos = new;

        Ok(new)
    }
}

impl<T: DriveTarget> DriveTarget for AlignedTarget<T> {
    fn sync(&mut self) -> io::Result<()> {
        self.flush_sector()?;
        self.inner.sync()
    }

    fn discard_cache(&mut self) -> io::Result<()> {
        self.flush_sector()?;
        self.loaded = false;
        self.inner.discard_cache()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const SECTOR: usize = 512;

    /// A disk that, like a raw Windows disk, rejects anything not sector aligned.
    struct StrictDisk(Cursor<Vec<u8>>);

    impl StrictDisk {
        fn new(bytes: Vec<u8>) -> Self {
            Self(Cursor::new(bytes))
        }

        fn check(&self, buf: &[u8]) -> io::Result<()> {
            if !self.0.position().is_multiple_of(SECTOR as u64)
                || !buf.len().is_multiple_of(SECTOR)
                || !(buf.as_ptr() as usize).is_multiple_of(SECTOR)
            {
                return Err(io::Error::other("unaligned I/O"));
            }

            Ok(())
        }
    }

    impl Read for StrictDisk {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.check(buf)?;
            self.0.read(buf)
        }
    }

    impl Write for StrictDisk {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            self.check(buf)?;
            self.0.write(buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl Seek for StrictDisk {
        fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
            self.0.seek(pos)
        }
    }

    impl DriveTarget for StrictDisk {
        fn sync(&mut self) -> io::Result<()> {
            Ok(())
        }

        fn discard_cache(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn pattern(len: usize) -> Vec<u8> {
        (0..len).map(|i| (i % 251) as u8).collect()
    }

    fn target(disk: Vec<u8>) -> AlignedTarget<StrictDisk> {
        let size = disk.len() as u64;

        AlignedTarget::new(StrictDisk::new(disk), SECTOR, size)
    }

    #[test]
    fn odd_sized_writes_end_up_contiguous_and_the_rest_of_the_last_sector_is_kept() {
        let data = pattern(5000);
        let mut disk = target(vec![0xEE; 8192]);

        for piece in data.chunks(777) {
            disk.write_all(piece).unwrap();
        }
        disk.sync().unwrap();

        let bytes = disk.inner.0.into_inner();
        assert_eq!(&bytes[..5000], &data[..]);
        // What followed the data in its last sector is still there, as is everything after.
        assert!(bytes[5000..].iter().all(|b| *b == 0xEE));
    }

    #[test]
    fn whole_sectors_reach_the_drive_from_aligned_memory_whatever_the_callers_address() {
        let source = pattern(8193);
        let mut disk = target(vec![0; 16384]);

        // Starts one byte into the vector, so its address is not sector aligned.
        disk.write_all(&source[1..]).unwrap();
        disk.sync().unwrap();

        assert_eq!(&disk.inner.0.into_inner()[..8192], &source[1..]);
    }

    #[test]
    fn a_write_in_the_middle_of_a_sector_keeps_its_neighbours() {
        let original = pattern(4096);
        let mut disk = target(original.clone());

        disk.seek(SeekFrom::Start(700)).unwrap();
        disk.write_all(&[9; 10]).unwrap();
        disk.sync().unwrap();

        let mut expected = original;
        expected[700..710].fill(9);
        assert_eq!(disk.inner.0.into_inner(), expected);
    }

    #[test]
    fn bytes_read_back_at_any_offset_are_the_ones_written() {
        let data = pattern(4096);
        let mut disk = target(data.clone());

        disk.seek(SeekFrom::Start(1000)).unwrap();
        let mut out = vec![0u8; 1500];
        disk.read_exact(&mut out).unwrap();

        assert_eq!(&out[..], &data[1000..2500]);
    }

    #[test]
    fn a_write_still_pending_is_visible_to_a_read() {
        let mut disk = target(vec![0; 2048]);

        disk.write_all(&[7; 100]).unwrap();
        disk.seek(SeekFrom::Start(0)).unwrap();
        let mut out = [0u8; 100];
        disk.read_exact(&mut out).unwrap();

        assert_eq!(out, [7; 100]);
    }
}
