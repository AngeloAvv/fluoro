//! Splitting a WIM into `.swm` parts that each fit FAT32's 4 GiB file limit.
//!
//! A WIM keeps every file content ("blob") as a resource and indexes them in a lookup table; a
//! split WIM is the same blobs spread over several files, each with its own header and lookup
//! table. Blobs are copied as they are (compressed or not), nothing is decompressed, so the
//! split is as fast as the read and needs no temporary space.
//!
//! Editing an image (Customization adds an `unattend.xml` to `boot.wim`) and converting an
//! ESD need a full WIM implementation: they go through wimlib, see [`Wim`].

use std::fmt;
use std::io::{self, Read, Seek, SeekFrom, Write};

mod edit;

pub use edit::{
    add_file, export_esd_to_wim, export_esd_to_wim_with_progress, Images, Wim, WimCompression,
    WimEditError,
};

const HEADER_SIZE: usize = 208;
const ENTRY_SIZE: usize = 50;
const MAGIC: &[u8; 8] = b"MSWIM\0\0\0";
const COPY_CHUNK: usize = 1 << 20;

const FLAG_FREE: u8 = 0x01;
const FLAG_METADATA: u8 = 0x02;
const FLAG_SOLID: u8 = 0x10;
const HEADER_FLAG_SPANNED: u32 = 0x8;
/// Never read more than this for the lookup table or the XML data.
const MAX_TABLE_BYTES: u64 = 256 << 20;

#[derive(Debug)]
pub enum WimError {
    Io(io::Error),
    /// The file is not a WIM.
    NotAWim,
    /// A WIM that cannot be split by copying its resources (solid, or already split).
    Unsupported(&'static str),
    /// One resource is bigger than a part can be.
    BlobTooLarge,
    Cancelled,
}

impl fmt::Display for WimError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WimError::Io(e) => write!(f, "{e}"),
            WimError::NotAWim => write!(f, "not a WIM file"),
            WimError::Unsupported(why) => write!(f, "the WIM cannot be split: {why}"),
            WimError::BlobTooLarge => write!(f, "a file inside the WIM is larger than a part"),
            WimError::Cancelled => write!(f, "cancelled"),
        }
    }
}

impl std::error::Error for WimError {}

impl From<io::Error> for WimError {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::UnexpectedEof => WimError::NotAWim,
            _ => WimError::Io(e),
        }
    }
}

/// A resource header as stored on disk (`RESHDR_DISK_SHORT`).
#[derive(Debug, Clone, Copy)]
struct Resource {
    size: u64,
    flags: u8,
    offset: u64,
    original_size: u64,
}

impl Resource {
    fn parse(b: &[u8]) -> Self {
        let word = u64::from_le_bytes(b[0..8].try_into().unwrap());
        Self {
            size: word & 0x00FF_FFFF_FFFF_FFFF,
            flags: (word >> 56) as u8,
            offset: u64::from_le_bytes(b[8..16].try_into().unwrap()),
            original_size: u64::from_le_bytes(b[16..24].try_into().unwrap()),
        }
    }

    fn write(&self, out: &mut [u8]) {
        out[0..8].copy_from_slice(&(self.size | ((self.flags as u64) << 56)).to_le_bytes());
        out[8..16].copy_from_slice(&self.offset.to_le_bytes());
        out[16..24].copy_from_slice(&self.original_size.to_le_bytes());
    }
}

struct Blob {
    resource: Resource,
    ref_count: u32,
    hash: [u8; 20],
}

fn read_resource<R: Read + Seek>(source: &mut R, r: &Resource) -> Result<Vec<u8>, WimError> {
    if r.size > MAX_TABLE_BYTES {
        return Err(WimError::NotAWim);
    }
    let mut data = vec![0u8; r.size as usize];
    source.seek(SeekFrom::Start(r.offset))?;
    source.read_exact(&mut data)?;
    Ok(data)
}

/// Splits the WIM read from `source` into parts of at most `max_part_bytes`.
///
/// `create_part(number, total, bytes)` opens the sink of part `number` (1-based), which will
/// receive exactly `bytes` bytes. The parts are written one after the other, never two at once. `progress` receives the bytes of resources
/// copied so far out of the returned total; `cancelled` is polled between chunks.
pub fn split_wim<R, W>(
    source: &mut R,
    max_part_bytes: u64,
    create_part: &mut dyn FnMut(u16, u16, u64) -> io::Result<W>,
    progress: &mut dyn FnMut(u64, u64),
    cancelled: &dyn Fn() -> bool,
) -> Result<u16, WimError>
where
    R: Read + Seek,
    W: Write,
{
    let mut header = [0u8; HEADER_SIZE];
    source.seek(SeekFrom::Start(0))?;
    source.read_exact(&mut header)?;
    if &header[0..8] != MAGIC || u32::from_le_bytes(header[8..12].try_into().unwrap()) != 208 {
        return Err(WimError::NotAWim);
    }
    let flags = u32::from_le_bytes(header[16..20].try_into().unwrap());
    let part_number = u16::from_le_bytes([header[40], header[41]]);
    let total_parts = u16::from_le_bytes([header[42], header[43]]);
    if flags & HEADER_FLAG_SPANNED != 0 || part_number > 1 || total_parts > 1 {
        return Err(WimError::Unsupported("it is already split"));
    }

    let table_resource = Resource::parse(&header[48..72]);
    let xml_resource = Resource::parse(&header[72..96]);
    let boot_metadata = Resource::parse(&header[96..120]);
    let table = read_resource(source, &table_resource)?;
    let xml = read_resource(source, &xml_resource)?;
    if table.len() % ENTRY_SIZE != 0 {
        return Err(WimError::NotAWim);
    }

    let mut blobs = Vec::new();
    for e in table.as_chunks::<ENTRY_SIZE>().0 {
        let resource = Resource::parse(&e[0..24]);
        if resource.flags & FLAG_FREE != 0 {
            continue;
        }
        if resource.flags & FLAG_SOLID != 0 {
            return Err(WimError::Unsupported("its resources are solid-compressed"));
        }
        blobs.push(Blob {
            resource,
            ref_count: u32::from_le_bytes(e[26..30].try_into().unwrap()),
            hash: e[30..50].try_into().unwrap(),
        });
    }

    let groups = assign_parts(&blobs, xml.len() as u64, max_part_bytes)?;
    let total = groups.len() as u16;
    let total_bytes: u64 = blobs.iter().map(|b| b.resource.size).sum();
    let mut copied = 0u64;
    progress(0, total_bytes);

    for (index, group) in groups.iter().enumerate() {
        let number = index as u16 + 1;
        // Layout: header, resources, lookup table, XML data.
        let mut offset = HEADER_SIZE as u64;
        let mut placed = Vec::with_capacity(group.len());
        for &i in group {
            let mut resource = blobs[i].resource;
            resource.offset = offset;
            offset += resource.size;
            placed.push((i, resource));
        }
        let new_table = Resource {
            size: (placed.len() * ENTRY_SIZE) as u64,
            flags: 0,
            offset,
            original_size: (placed.len() * ENTRY_SIZE) as u64,
        };
        let new_xml = Resource {
            size: xml.len() as u64,
            flags: 0,
            offset: new_table.offset + new_table.size,
            original_size: xml.len() as u64,
        };

        let mut out = create_part(number, total, new_xml.offset + new_xml.size)?;
        let mut part_header = header;
        part_header[16..20].copy_from_slice(&(flags | HEADER_FLAG_SPANNED).to_le_bytes());
        part_header[40..42].copy_from_slice(&number.to_le_bytes());
        part_header[42..44].copy_from_slice(&total.to_le_bytes());
        new_table.write(&mut part_header[48..72]);
        new_xml.write(&mut part_header[72..96]);
        // The boot metadata and the integrity table live in the first part only.
        part_header[96..120].fill(0);
        part_header[120..124].fill(0);
        part_header[124..148].fill(0);
        if let Some((_, moved)) = placed.iter().find(|(i, r)| {
            r.flags & FLAG_METADATA != 0 && blobs[*i].resource.offset == boot_metadata.offset
        }) {
            moved.write(&mut part_header[96..120]);
            part_header[120..124].copy_from_slice(&header[120..124]);
        }
        out.write_all(&part_header)?;

        for (i, _) in &placed {
            let resource = blobs[*i].resource;
            source.seek(SeekFrom::Start(resource.offset))?;
            let mut buffer = vec![0u8; COPY_CHUNK.min(resource.size as usize).max(1)];
            let mut left = resource.size;
            while left > 0 {
                if cancelled() {
                    return Err(WimError::Cancelled);
                }
                let take = (buffer.len() as u64).min(left) as usize;
                source.read_exact(&mut buffer[..take])?;
                out.write_all(&buffer[..take])?;
                left -= take as u64;
                copied += take as u64;
                progress(copied, total_bytes);
            }
        }

        let mut entries = Vec::with_capacity(placed.len() * ENTRY_SIZE);
        for (i, resource) in &placed {
            let mut entry = [0u8; ENTRY_SIZE];
            resource.write(&mut entry[0..24]);
            entry[24..26].copy_from_slice(&number.to_le_bytes());
            entry[26..30].copy_from_slice(&blobs[*i].ref_count.to_le_bytes());
            entry[30..50].copy_from_slice(&blobs[*i].hash);
            entries.extend_from_slice(&entry);
        }
        out.write_all(&entries)?;
        out.write_all(&xml)?;
        out.flush()?;
    }

    Ok(total)
}

/// Decides which blobs go in which part: metadata resources first (in part one), the rest in
/// the order they sit in the source so reads stay sequential.
fn assign_parts(
    blobs: &[Blob],
    xml_len: u64,
    max_part_bytes: u64,
) -> Result<Vec<Vec<usize>>, WimError> {
    let mut order: Vec<usize> = (0..blobs.len()).collect();
    order.sort_by_key(|&i| {
        (
            blobs[i].resource.flags & FLAG_METADATA == 0,
            blobs[i].resource.offset,
        )
    });

    let fixed = HEADER_SIZE as u64 + xml_len;
    let mut parts: Vec<Vec<usize>> = vec![Vec::new()];
    let mut used = fixed;
    for i in order {
        let cost = blobs[i].resource.size + ENTRY_SIZE as u64;
        if fixed + cost > max_part_bytes {
            return Err(WimError::BlobTooLarge);
        }
        if used + cost > max_part_bytes {
            parts.push(Vec::new());
            used = fixed;
        }
        parts.last_mut().expect("one part").push(i);
        used += cost;
    }
    Ok(parts)
}
