//! Compressed Images: detection by magic bytes, on-the-fly decompression and, when the
//! container records it, the uncompressed size.
//!
//! A compressed Image is only ever copied `Raw`, so everything here is a plain byte stream.

use std::fs::File;
use std::io::{self, BufReader, Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// The compression formats Fluoro decompresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    Xz,
    Gzip,
    Zstd,
    Bzip2,
}

const XZ_MAGIC: &[u8] = &[0xFD, b'7', b'z', b'X', b'Z', 0x00];
const GZIP_MAGIC: &[u8] = &[0x1F, 0x8B];
const ZSTD_MAGIC: &[u8] = &[0x28, 0xB5, 0x2F, 0xFD];
const BZIP2_MAGIC: &[u8] = b"BZh";

impl Compression {
    /// Recognises a format from the first bytes of a file; the extension is never trusted.
    pub fn detect(head: &[u8]) -> Option<Self> {
        if head.starts_with(XZ_MAGIC) {
            Some(Self::Xz)
        } else if head.starts_with(GZIP_MAGIC) {
            Some(Self::Gzip)
        } else if head.starts_with(ZSTD_MAGIC) {
            Some(Self::Zstd)
        } else if head.starts_with(BZIP2_MAGIC) {
            Some(Self::Bzip2)
        } else {
            None
        }
    }
}

/// The Image's bytes as the Drive must receive them, plus how much of the file was consumed.
pub struct ImageSource {
    reader: Box<dyn Read + Send>,
    consumed: Arc<AtomicU64>,
}

impl ImageSource {
    /// Opens `path`, decompressing it when it is one of the supported formats.
    pub fn open(path: &Path) -> io::Result<Self> {
        let mut file = File::open(path)?;
        let compression = sniff(&mut file)?;
        let consumed = Arc::new(AtomicU64::new(0));
        let counted = CountingReader {
            inner: BufReader::with_capacity(1 << 20, file),
            consumed: consumed.clone(),
        };
        let reader: Box<dyn Read + Send> = match compression {
            None => Box::new(counted),
            Some(Compression::Xz) => Box::new(liblzma::read::XzDecoder::new_multi_decoder(counted)),
            Some(Compression::Gzip) => Box::new(flate2::read::MultiGzDecoder::new(counted)),
            Some(Compression::Zstd) => Box::new(ZstdFrames::new(counted)?),
            Some(Compression::Bzip2) => Box::new(bzip2::read::MultiBzDecoder::new(counted)),
        };

        Ok(Self { reader, consumed })
    }

    /// How many bytes of the file on disk (compressed or not) were read so far.
    pub fn consumed_bytes(&self) -> u64 {
        self.consumed.load(Ordering::Relaxed)
    }

    /// A handle that keeps counting after the source moved elsewhere.
    pub fn consumed_counter(&self) -> Arc<AtomicU64> {
        self.consumed.clone()
    }
}

impl Read for ImageSource {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.reader.read(buf)
    }
}

/// The compression of the file at `path`, if any.
pub fn detect_file(path: &Path) -> io::Result<Option<Compression>> {
    sniff(&mut File::open(path)?)
}

fn sniff(file: &mut File) -> io::Result<Option<Compression>> {
    let mut head = [0u8; 6];
    let mut filled = 0;
    while filled < head.len() {
        match file.read(&mut head[filled..])? {
            0 => break,
            n => filled += n,
        }
    }
    file.seek(SeekFrom::Start(0))?;

    Ok(Compression::detect(&head[..filled]))
}

struct CountingReader<R> {
    inner: R,
    consumed: Arc<AtomicU64>,
}

impl<R: Read> Read for CountingReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.inner.read(buf)?;
        self.consumed.fetch_add(n as u64, Ordering::Relaxed);
        Ok(n)
    }
}

type ZstdDecoder<R> =
    ruzstd::decoding::StreamingDecoder<PeekReader<R>, ruzstd::decoding::FrameDecoder>;

/// `ruzstd` decodes one frame per decoder; an Image may be several concatenated frames.
struct ZstdFrames<R: Read> {
    decoder: Option<ZstdDecoder<R>>,
}

impl<R: Read> ZstdFrames<R> {
    fn new(inner: R) -> io::Result<Self> {
        let source = PeekReader {
            inner,
            peeked: None,
        };

        Ok(Self {
            decoder: Some(new_zstd_frame(source)?),
        })
    }
}

fn new_zstd_frame<R: Read>(source: PeekReader<R>) -> io::Result<ZstdDecoder<R>> {
    ruzstd::decoding::StreamingDecoder::new_with_decoder(
        source,
        ruzstd::decoding::FrameDecoder::new(),
    )
    .map_err(io::Error::other)
}

impl<R: Read> Read for ZstdFrames<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        loop {
            let Some(decoder) = self.decoder.as_mut() else {
                return Ok(0);
            };
            let read = decoder.read(buf)?;
            if read > 0 || buf.is_empty() {
                return Ok(read);
            }
            // The frame is over: another one may follow.
            let mut source = self.decoder.take().map(ZstdDecoder::into_inner).unwrap();
            if source.has_more()? {
                self.decoder = Some(new_zstd_frame(source)?);
            }
        }
    }
}

/// A reader that can tell whether more bytes follow without losing them.
struct PeekReader<R> {
    inner: R,
    peeked: Option<u8>,
}

impl<R: Read> PeekReader<R> {
    fn has_more(&mut self) -> io::Result<bool> {
        if self.peeked.is_some() {
            return Ok(true);
        }
        let mut byte = [0u8; 1];
        match self.inner.read(&mut byte)? {
            0 => Ok(false),
            _ => {
                self.peeked = Some(byte[0]);
                Ok(true)
            }
        }
    }
}

impl<R: Read> Read for PeekReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if let Some(byte) = self.peeked.take() {
            buf[0] = byte;
            return Ok(1);
        }
        self.inner.read(buf)
    }
}

/// The uncompressed size when the container records it reliably, otherwise `None`.
///
/// - xz: the stream index lists every block's size (concatenated streams are summed);
/// - zstd: the first frame header, when it records its content size (taken as the whole
///   Image: a multi-frame file whose first frame says so is not told apart);
/// - gzip: the 32-bit size trailer, only when it cannot have wrapped around;
/// - bzip2: never recorded.
///
/// The Flash engine never trusts this number to stop copying: it reads until the end.
pub fn uncompressed_size(path: &Path, compression: Compression) -> io::Result<Option<u64>> {
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();

    match compression {
        Compression::Xz => xz_size(&mut file, len),
        Compression::Zstd => zstd_size(&mut file),
        Compression::Gzip => gzip_size(&mut file, len),
        Compression::Bzip2 => Ok(None),
    }
}

fn gzip_size(file: &mut File, len: u64) -> io::Result<Option<u64>> {
    // Deflate never expands more than ~1032:1, so below 4 GiB the trailer is unambiguous.
    // A file made of several members would still be under-reported: they are rare for
    // disk images and only skew the progress, never the copy.
    if len < 18 || len.saturating_mul(1032) >= 1 << 32 {
        return Ok(None);
    }
    file.seek(SeekFrom::End(-4))?;
    let mut trailer = [0u8; 4];
    file.read_exact(&mut trailer)?;

    Ok(Some(u32::from_le_bytes(trailer) as u64))
}

fn zstd_size(file: &mut File) -> io::Result<Option<u64>> {
    let mut head = [0u8; 14];
    let read = read_up_to(file, &mut head)?;
    if read < 6 {
        return Ok(None);
    }
    let descriptor = head[4];
    let single_segment = descriptor & 0x20 != 0;
    let dictionary = [0, 1, 2, 4][(descriptor & 0x03) as usize];
    let content_size_field = (descriptor >> 6) as usize;
    let size_bytes = match content_size_field {
        0 if single_segment => 1,
        0 => return Ok(None),
        1 => 2,
        2 => 4,
        _ => 8,
    };
    let offset = 5 + usize::from(!single_segment) + dictionary;
    let Some(raw) = head.get(offset..offset + size_bytes) else {
        return Ok(None);
    };
    let mut value = [0u8; 8];
    value[..size_bytes].copy_from_slice(raw);
    let value = u64::from_le_bytes(value);

    Ok(Some(if content_size_field == 1 {
        value + 256
    } else {
        value
    }))
}

fn read_up_to(file: &mut File, buf: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match file.read(&mut buf[filled..])? {
            0 => break,
            n => filled += n,
        }
    }

    Ok(filled)
}

/// Sums the uncompressed sizes recorded in the index of every xz stream in the file,
/// walking back from the end.
fn xz_size(file: &mut File, len: u64) -> io::Result<Option<u64>> {
    let mut end = len;
    let mut total = 0u64;
    let mut streams = 0;
    loop {
        // Stream padding: zero bytes in multiples of four between streams.
        while end >= 4 {
            let mut word = [0u8; 4];
            file.seek(SeekFrom::Start(end - 4))?;
            file.read_exact(&mut word)?;
            if word != [0; 4] {
                break;
            }
            end -= 4;
        }
        if end == 0 && streams > 0 {
            return Ok(Some(total));
        }
        if end < 24 {
            return Ok(None);
        }
        let mut footer = [0u8; 12];
        file.seek(SeekFrom::Start(end - 12))?;
        file.read_exact(&mut footer)?;
        if &footer[10..] != b"YZ" {
            return Ok(None);
        }
        let backward =
            (u32::from_le_bytes([footer[4], footer[5], footer[6], footer[7]]) as u64 + 1) * 4;
        if backward + 24 > end {
            return Ok(None);
        }
        let index_start = end - 12 - backward;
        let mut index = vec![0u8; backward as usize];
        file.seek(SeekFrom::Start(index_start))?;
        file.read_exact(&mut index)?;
        let Some((uncompressed, padded_blocks)) = parse_xz_index(&index) else {
            return Ok(None);
        };
        total = total.saturating_add(uncompressed);
        streams += 1;
        let stream_size = 12 + padded_blocks + backward + 12;
        if stream_size > end {
            return Ok(None);
        }
        end -= stream_size;
        if end == 0 {
            return Ok(Some(total));
        }
    }
}

/// Returns (sum of uncompressed sizes, sum of the 4-byte padded block sizes).
fn parse_xz_index(index: &[u8]) -> Option<(u64, u64)> {
    if *index.first()? != 0 {
        return None;
    }
    let mut cursor = 1;
    let records = read_vli(index, &mut cursor)?;
    let (mut uncompressed, mut blocks) = (0u64, 0u64);
    for _ in 0..records {
        let unpadded = read_vli(index, &mut cursor)?;
        let size = read_vli(index, &mut cursor)?;
        uncompressed = uncompressed.checked_add(size)?;
        blocks = blocks.checked_add(unpadded.checked_add(3)? / 4 * 4)?;
    }

    Some((uncompressed, blocks))
}

fn read_vli(data: &[u8], cursor: &mut usize) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..63).step_by(7) {
        let byte = *data.get(*cursor)?;
        *cursor += 1;
        value |= u64::from(byte & 0x7F) << shift;
        if byte & 0x80 == 0 {
            return Some(value);
        }
    }

    None
}
