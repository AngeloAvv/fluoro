//! Writing the partition table and exposing one partition as its own byte range.

use std::io::{self, Read, Seek, SeekFrom, Write};

use super::helper::fill_random;
use super::{ms_sys, DriveTarget, PartitionScheme};

pub(super) const SECTOR: u64 = 512;
/// The partition starts 1 MiB in: aligned for every flash erase block size, and clear of the GPT.
pub(super) const FIRST_PARTITION_LBA: u64 = 2048;
/// Sectors cleared at both ends of the Drive: the old partition tables (primary and the GPT
/// backup) must not outlive the Flash.
const WIPED_BYTES: u64 = 1024 * 1024;
/// Sectors a GPT's partition entry array takes (128 entries of 128 bytes).
const ENTRY_SECTORS: u64 = 32;
/// What the end of the Drive holds for GPT: the backup entries and the backup header.
const GPT_TAIL_SECTORS: u64 = ENTRY_SECTORS + 1;
const GPT_HEADER_BYTES: u32 = 92;
const GPT_ENTRIES: u32 = 128;
const GPT_ENTRY_BYTES: u32 = 128;
/// EBD0A0A2-B9E5-4433-87C0-68B6B72699C7, "Microsoft basic data", in the on-disk byte order.
const BASIC_DATA_GUID: [u8; 16] = [
    0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44, 0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26, 0x99, 0xC7,
];
const MBR_PARTITION_TABLE: usize = 446;
const TYPE_FAT32_LBA: u8 = 0x0C;
const TYPE_GPT_PROTECTIVE: u8 = 0xEE;
const ACTIVE: u8 = 0x80;

/// One partition inside the Drive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Partition {
    pub start_lba: u64,
    pub sectors: u64,
}

impl Partition {
    pub(super) fn offset(&self) -> u64 {
        self.start_lba * SECTOR
    }

    pub(super) fn len(&self) -> u64 {
        self.sectors * SECTOR
    }
}

/// Wipes the old partition tables and writes the one the plan asks for: a partition spanning
/// the rest of the Drive, active and with the Windows boot code for MBR, a protective MBR and a
/// GPT with a backup for GPT. `drive_bytes` is the size of the Drive.
pub(super) fn write_partition_table(
    target: &mut dyn DriveTarget,
    drive_bytes: u64,
    scheme: PartitionScheme,
) -> io::Result<Partition> {
    let total_sectors = drive_bytes / SECTOR;
    if total_sectors <= FIRST_PARTITION_LBA + GPT_TAIL_SECTORS {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "the Drive is too small to partition",
        ));
    }

    wipe(target, 0, WIPED_BYTES.min(drive_bytes))?;
    if drive_bytes > 2 * WIPED_BYTES {
        wipe(target, drive_bytes - WIPED_BYTES, WIPED_BYTES)?;
    }
    let partition = match scheme {
        PartitionScheme::Mbr => write_mbr(target, total_sectors)?,
        PartitionScheme::Gpt => write_gpt(target, total_sectors)?,
    };
    target.sync()?;

    Ok(partition)
}

/// An MBR with one active FAT32 partition and the Windows boot code (BIOS boot).
fn write_mbr(target: &mut dyn DriveTarget, total_sectors: u64) -> io::Result<Partition> {
    let partition = Partition {
        start_lba: FIRST_PARTITION_LBA,
        sectors: total_sectors.min(u32::MAX as u64) - FIRST_PARTITION_LBA,
    };

    let mut sector = [0u8; SECTOR as usize];
    sector[..ms_sys::MBR_WIN7.len()].copy_from_slice(&ms_sys::MBR_WIN7);
    sector[440..444].copy_from_slice(&disk_signature().to_le_bytes());
    let entry = &mut sector[MBR_PARTITION_TABLE..MBR_PARTITION_TABLE + 16];
    entry[0] = ACTIVE;
    entry[1..4].copy_from_slice(&chs(partition.start_lba));
    entry[4] = TYPE_FAT32_LBA;
    entry[5..8].copy_from_slice(&chs(partition.start_lba + partition.sectors - 1));
    entry[8..12].copy_from_slice(&(partition.start_lba as u32).to_le_bytes());
    entry[12..16].copy_from_slice(&(partition.sectors as u32).to_le_bytes());
    sector[510] = 0x55;
    sector[511] = 0xAA;
    target.seek(SeekFrom::Start(0))?;
    target.write_all(&sector)?;

    Ok(partition)
}

/// A protective MBR, the primary GPT and its backup, with one basic data partition spanning
/// the rest of the Drive (UEFI boot only: there is no BIOS boot code).
fn write_gpt(target: &mut dyn DriveTarget, total_sectors: u64) -> io::Result<Partition> {
    let last_lba = total_sectors - 1;
    let first_usable = 2 + ENTRY_SECTORS;
    let last_usable = last_lba - 1 - ENTRY_SECTORS;
    // FAT32 counts its sectors in 32 bits.
    let end_lba = last_usable.min(FIRST_PARTITION_LBA + u32::MAX as u64 - 1);
    let partition = Partition {
        start_lba: FIRST_PARTITION_LBA,
        sectors: end_lba - FIRST_PARTITION_LBA + 1,
    };

    let mut protective = [0u8; SECTOR as usize];
    let entry = &mut protective[MBR_PARTITION_TABLE..MBR_PARTITION_TABLE + 16];
    entry[1..4].copy_from_slice(&[0x00, 0x02, 0x00]);
    entry[4] = TYPE_GPT_PROTECTIVE;
    entry[5..8].copy_from_slice(&[0xFE, 0xFF, 0xFF]);
    entry[8..12].copy_from_slice(&1u32.to_le_bytes());
    entry[12..16].copy_from_slice(&(last_lba.min(u32::MAX as u64) as u32).to_le_bytes());
    protective[510] = 0x55;
    protective[511] = 0xAA;

    let mut entries = vec![0u8; (ENTRY_SECTORS * SECTOR) as usize];
    entries[0..16].copy_from_slice(&BASIC_DATA_GUID);
    entries[16..32].copy_from_slice(&random_guid()?);
    entries[32..40].copy_from_slice(&partition.start_lba.to_le_bytes());
    entries[40..48].copy_from_slice(&end_lba.to_le_bytes());
    for (n, unit) in "Fluoro".encode_utf16().enumerate() {
        entries[56 + 2 * n..58 + 2 * n].copy_from_slice(&unit.to_le_bytes());
    }
    let entries_crc = crc32(&entries);
    let disk_guid = random_guid()?;
    let header = |own: u64, other: u64, entries_lba: u64| {
        let mut h = [0u8; SECTOR as usize];
        h[0..8].copy_from_slice(b"EFI PART");
        h[8..12].copy_from_slice(&0x0001_0000u32.to_le_bytes());
        h[12..16].copy_from_slice(&GPT_HEADER_BYTES.to_le_bytes());
        h[24..32].copy_from_slice(&own.to_le_bytes());
        h[32..40].copy_from_slice(&other.to_le_bytes());
        h[40..48].copy_from_slice(&first_usable.to_le_bytes());
        h[48..56].copy_from_slice(&last_usable.to_le_bytes());
        h[56..72].copy_from_slice(&disk_guid);
        h[72..80].copy_from_slice(&entries_lba.to_le_bytes());
        h[80..84].copy_from_slice(&GPT_ENTRIES.to_le_bytes());
        h[84..88].copy_from_slice(&GPT_ENTRY_BYTES.to_le_bytes());
        h[88..92].copy_from_slice(&entries_crc.to_le_bytes());
        let crc = crc32(&h[..GPT_HEADER_BYTES as usize]);
        h[16..20].copy_from_slice(&crc.to_le_bytes());
        h
    };
    let backup_entries_lba = last_lba - ENTRY_SECTORS;

    // The backup goes first and the primary last: a Drive pulled out half way never looks like
    // a valid GPT with a missing backup.
    write_at(target, backup_entries_lba * SECTOR, &entries)?;
    write_at(
        target,
        last_lba * SECTOR,
        &header(last_lba, 1, backup_entries_lba),
    )?;
    write_at(target, 2 * SECTOR, &entries)?;
    write_at(target, SECTOR, &header(1, last_lba, 2))?;
    write_at(target, 0, &protective)?;

    Ok(partition)
}

fn write_at(target: &mut dyn DriveTarget, offset: u64, data: &[u8]) -> io::Result<()> {
    target.seek(SeekFrom::Start(offset))?;
    target.write_all(data)
}

/// A random (version 4) GUID in the on-disk byte order.
fn random_guid() -> io::Result<[u8; 16]> {
    let mut guid = [0u8; 16];
    fill_random(&mut guid)?;
    // The version and variant bits sit in the last bytes of the first three fields' layout.
    guid[7] = (guid[7] & 0x0F) | 0x40;
    guid[8] = (guid[8] & 0x3F) | 0x80;

    Ok(guid)
}

/// The CRC-32 of the GPT (IEEE, reflected).
fn crc32(data: &[u8]) -> u32 {
    let mut crc = !0u32;
    for byte in data {
        crc ^= *byte as u32;
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xEDB8_8320 & (crc & 1).wrapping_neg());
        }
    }

    !crc
}

fn wipe(target: &mut dyn DriveTarget, from: u64, len: u64) -> io::Result<()> {
    let zeros = vec![0u8; 64 * 1024];
    target.seek(SeekFrom::Start(from))?;
    let mut left = len;
    while left > 0 {
        let n = left.min(zeros.len() as u64) as usize;
        target.write_all(&zeros[..n])?;
        left -= n as u64;
    }
    Ok(())
}

/// CHS address for an LBA, saturated to the maximum for the big Drives CHS cannot reach.
fn chs(lba: u64) -> [u8; 3] {
    const HEADS: u64 = 255;
    const SECTORS_PER_TRACK: u64 = 63;
    let cylinder = lba / (HEADS * SECTORS_PER_TRACK);
    if cylinder > 1023 {
        return [0xFE, 0xFF, 0xFF];
    }
    let head = (lba / SECTORS_PER_TRACK) % HEADS;
    let sector = lba % SECTORS_PER_TRACK + 1;
    [
        head as u8,
        (sector as u8) | (((cylinder >> 8) as u8) << 6),
        cylinder as u8,
    ]
}

/// Windows tells disks apart by this: any value that is unlikely to repeat will do.
fn disk_signature() -> u32 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(1);
    (now as u32) ^ ((now >> 32) as u32) ^ std::process::id()
}

/// A window onto one partition of a Drive: offset 0 is the partition's first byte.
pub(super) struct PartitionView<'a> {
    target: &'a mut dyn DriveTarget,
    start: u64,
    len: u64,
    position: u64,
}

impl<'a> PartitionView<'a> {
    pub(super) fn new(target: &'a mut dyn DriveTarget, partition: Partition) -> Self {
        Self {
            target,
            start: partition.offset(),
            len: partition.len(),
            position: 0,
        }
    }
}

impl PartitionView<'_> {
    pub(super) fn push(&mut self) -> io::Result<()> {
        self.target.sync()
    }
}

impl Read for PartitionView<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let room = self.len.saturating_sub(self.position) as usize;
        let n = buf.len().min(room);
        if n == 0 {
            return Ok(0);
        }
        self.target
            .seek(SeekFrom::Start(self.start + self.position))?;
        let read = self.target.read(&mut buf[..n])?;
        self.position += read as u64;
        Ok(read)
    }
}

impl Write for PartitionView<'_> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let room = self.len.saturating_sub(self.position) as usize;
        let n = buf.len().min(room);
        if n == 0 && !buf.is_empty() {
            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "no space left on the partition",
            ));
        }
        self.target
            .seek(SeekFrom::Start(self.start + self.position))?;
        let written = self.target.write(&buf[..n])?;
        self.position += written as u64;
        Ok(written)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.target.flush()
    }
}

impl Seek for PartitionView<'_> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let target = match from {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(d) => self.len.checked_add_signed(d),
            SeekFrom::Current(d) => self.position.checked_add_signed(d),
        };
        match target {
            Some(n) => {
                self.position = n;
                Ok(n)
            }
            None => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "seek before the start of the partition",
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::crc32;

    #[test]
    fn crc32_matches_the_standard_check_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
        assert_eq!(crc32(b""), 0);
    }
}
