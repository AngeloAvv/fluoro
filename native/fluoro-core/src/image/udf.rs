//! UDF (ECMA-167 / OSTA UDF 1.02 to 2.60, plain partitions): the filesystem Windows installers
//! use for their real file names and for files over 4 GiB, which ISO 9660 cannot size.

use std::fs::File;

use super::positioned::read_exact_at;
use super::tree::{Entry, Extent, Location};
use super::InspectError;

const BLOCK: u64 = 2048;
const ANCHOR_SECTOR: u64 = 256;
/// Descriptor sequences and directories bigger than this are not read.
const MAX_STRUCTURE_BYTES: u64 = 16 << 20;
/// A chain of allocation descriptor continuations longer than this is treated as corrupt.
const MAX_CONTINUATIONS: usize = 4096;

const TAG_PRIMARY_VOLUME: u16 = 1;
const TAG_ANCHOR: u16 = 2;
const TAG_VDS_POINTER: u16 = 3;
const TAG_PARTITION: u16 = 5;
const TAG_LOGICAL_VOLUME: u16 = 6;
const TAG_TERMINATING: u16 = 8;
const TAG_FILE_SET: u16 = 256;
const TAG_FILE_IDENTIFIER: u16 = 257;
const TAG_ALLOCATION_EXTENTS: u16 = 258;
const TAG_FILE_ENTRY: u16 = 261;
const TAG_EXTENDED_FILE_ENTRY: u16 = 266;

const FILE_TYPE_DIRECTORY: u8 = 4;
const FILE_TYPE_REGULAR: u8 = 5;

/// A file entry's address: partition map index and logical block inside that partition.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Icb {
    pub partition: u16,
    pub lbn: u32,
}

pub(super) struct Udf {
    /// Start sector of the partition each partition map entry refers to.
    partition_starts: Vec<u64>,
    root: Icb,
    pub label: Option<String>,
}

enum Data {
    Inline(Vec<u8>),
    Extents(Vec<Extent>),
}

struct FileEntry {
    file_type: u8,
    size: u64,
    data: Data,
}

fn le16(b: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([b[at], b[at + 1]])
}

fn le32(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes([b[at], b[at + 1], b[at + 2], b[at + 3]])
}

fn le64(b: &[u8], at: usize) -> u64 {
    let mut a = [0u8; 8];
    a.copy_from_slice(&b[at..at + 8]);
    u64::from_le_bytes(a)
}

fn tag_id(block: &[u8]) -> u16 {
    le16(block, 0)
}

/// Opens the UDF filesystem of the Image, `None` when it has none.
pub(super) fn open(file: &File, size_bytes: u64) -> Result<Option<Udf>, InspectError> {
    if size_bytes < (ANCHOR_SECTOR + 1) * BLOCK {
        return Ok(None);
    }
    let mut anchor = [0u8; BLOCK as usize];
    read_exact_at(file, &mut anchor, ANCHOR_SECTOR * BLOCK)?;
    if tag_id(&anchor) != TAG_ANCHOR {
        return Ok(None);
    }
    // Main volume descriptor sequence extent: length then location.
    let mut sequence = (le32(&anchor, 16) as u64, le32(&anchor, 20) as u64);

    let mut label = None;
    let mut partitions: Vec<(u16, u64)> = Vec::new(); // (partition number, start sector)
    let mut maps: Vec<u16> = Vec::new(); // partition number per partition map
    let mut fsd: Option<(u16, u32)> = None;
    let mut hops = 0;
    'sequence: loop {
        let blocks = (sequence.0.min(MAX_STRUCTURE_BYTES)) / BLOCK;
        let mut block = [0u8; BLOCK as usize];
        for i in 0..blocks {
            let at = (sequence.1 + i) * BLOCK;
            if at + BLOCK > size_bytes {
                break;
            }
            read_exact_at(file, &mut block, at)?;
            match tag_id(&block) {
                TAG_PRIMARY_VOLUME => label = label.or_else(|| dstring(&block[24..56])),
                TAG_PARTITION => partitions.push((le16(&block, 22), le32(&block, 188) as u64)),
                TAG_LOGICAL_VOLUME => {
                    if le32(&block, 212) as u64 != BLOCK {
                        return Ok(None);
                    }
                    // Logical volume contents use: a long_ad to the file set descriptor.
                    fsd = Some((le16(&block, 248 + 8), le32(&block, 248 + 4)));
                    let count = le32(&block, 268) as usize;
                    let mut at = 440;
                    for _ in 0..count {
                        let (kind, len) = (block[at], block[at + 1] as usize);
                        if kind != 1 || len < 6 {
                            // Virtual, sparable or metadata partitions are not supported.
                            return Ok(None);
                        }
                        maps.push(le16(&block, at + 4));
                        at += len;
                    }
                }
                TAG_VDS_POINTER => {
                    hops += 1;
                    if hops > 8 {
                        return Ok(None);
                    }
                    sequence = (le32(&block, 20) as u64, le32(&block, 24) as u64);
                    continue 'sequence;
                }
                TAG_TERMINATING => break,
                _ => {}
            }
        }
        break;
    }

    let (Some((fsd_partition, fsd_lbn)), false) = (fsd, maps.is_empty()) else {
        return Ok(None);
    };
    let partition_starts: Option<Vec<u64>> = maps
        .iter()
        .map(|number| partitions.iter().find(|p| p.0 == *number).map(|p| p.1))
        .collect();
    let Some(partition_starts) = partition_starts else {
        return Ok(None);
    };
    let Some(&fsd_start) = partition_starts.get(fsd_partition as usize) else {
        return Ok(None);
    };

    let mut set = [0u8; BLOCK as usize];
    read_exact_at(file, &mut set, (fsd_start + fsd_lbn as u64) * BLOCK)?;
    if tag_id(&set) != TAG_FILE_SET {
        return Ok(None);
    }
    let root = Icb {
        partition: le16(&set, 400 + 8),
        lbn: le32(&set, 400 + 4),
    };

    Ok(Some(Udf {
        partition_starts,
        root,
        label,
    }))
}

impl Udf {
    pub(super) fn root(&self, file: &File) -> Result<Entry, InspectError> {
        let entry = self.read_file_entry(file, self.root)?;
        Ok(Entry {
            name: String::new(),
            is_dir: entry.file_type == FILE_TYPE_DIRECTORY,
            size: entry.size,
            location: Location::Udf(self.root),
        })
    }

    pub(super) fn read_dir(&self, file: &File, dir: &Entry) -> Result<Vec<Entry>, InspectError> {
        let Location::Udf(icb) = dir.location else {
            return Ok(Vec::new());
        };
        if !dir.is_dir || dir.size > MAX_STRUCTURE_BYTES {
            return Ok(Vec::new());
        }
        let entry = self.read_file_entry(file, icb)?;
        let data = self.read_data(file, &entry)?;

        let mut entries = Vec::new();
        let mut at = 0usize;
        while at + 38 <= data.len() && tag_id(&data[at..]) == TAG_FILE_IDENTIFIER {
            let characteristics = data[at + 18];
            let id_len = data[at + 19] as usize;
            let child = Icb {
                partition: le16(&data, at + 20 + 8),
                lbn: le32(&data, at + 20 + 4),
            };
            let implementation_len = le16(&data, at + 36) as usize;
            let name_at = at + 38 + implementation_len;
            let Some(id) = data.get(name_at..name_at + id_len) else {
                break;
            };
            let parent = characteristics & 0x08 != 0;
            let deleted = characteristics & 0x04 != 0;
            if !parent && !deleted && !id.is_empty() {
                let child_entry = self.read_file_entry(file, child)?;
                if matches!(
                    child_entry.file_type,
                    FILE_TYPE_DIRECTORY | FILE_TYPE_REGULAR | 0
                ) {
                    entries.push(Entry {
                        name: decode_name(id),
                        is_dir: child_entry.file_type == FILE_TYPE_DIRECTORY,
                        size: child_entry.size,
                        location: Location::Udf(child),
                    });
                }
            }
            at = (name_at + id_len + 3) & !3;
        }
        Ok(entries)
    }

    pub(super) fn extents(&self, file: &File, entry: &Entry) -> Result<Vec<Extent>, InspectError> {
        let Location::Udf(icb) = entry.location else {
            return Ok(Vec::new());
        };
        match self.read_file_entry(file, icb)?.data {
            Data::Extents(extents) => Ok(extents),
            // Small files stored inside the entry itself have no place in the Image to read
            // from: callers go through `inline_data`.
            Data::Inline(_) => Ok(Vec::new()),
        }
    }

    /// The content of a file stored inside its own file entry, if it is.
    pub(super) fn inline_data(
        &self,
        file: &File,
        entry: &Entry,
    ) -> Result<Option<Vec<u8>>, InspectError> {
        let Location::Udf(icb) = entry.location else {
            return Ok(None);
        };
        match self.read_file_entry(file, icb)?.data {
            Data::Inline(bytes) => Ok(Some(bytes)),
            Data::Extents(_) => Ok(None),
        }
    }

    fn partition_start(&self, partition: u16) -> Result<u64, InspectError> {
        self.partition_starts
            .get(partition as usize)
            .copied()
            .ok_or(InspectError::NotAnImage)
    }

    fn read_file_entry(&self, file: &File, icb: Icb) -> Result<FileEntry, InspectError> {
        let start = self.partition_start(icb.partition)?;
        let mut block = vec![0u8; BLOCK as usize];
        read_exact_at(file, &mut block, (start + icb.lbn as u64) * BLOCK)?;
        let (ea_at, ad_len_at, ad_at) = match tag_id(&block) {
            TAG_FILE_ENTRY => (168, 172, 176),
            TAG_EXTENDED_FILE_ENTRY => (208, 212, 216),
            _ => return Err(InspectError::NotAnImage),
        };
        let file_type = block[16 + 11];
        let flags = le16(&block, 16 + 18);
        let size = le64(&block, 56);
        let ea_len = le32(&block, ea_at) as usize;
        let ad_len = le32(&block, ad_len_at) as usize;
        let ads_start = ad_at + ea_len;
        let ads = block
            .get(ads_start..ads_start + ad_len)
            .ok_or(InspectError::NotAnImage)?;

        let data = match flags & 7 {
            3 => Data::Inline(ads.to_vec()),
            kind @ (0 | 1) => {
                let mut extents = Vec::new();
                self.parse_descriptors(file, ads, kind == 1, icb.partition, &mut extents, 0)?;
                Data::Extents(extents)
            }
            _ => return Err(InspectError::NotAnImage),
        };
        Ok(FileEntry {
            file_type,
            size,
            data,
        })
    }

    fn parse_descriptors(
        &self,
        file: &File,
        ads: &[u8],
        long: bool,
        file_partition: u16,
        out: &mut Vec<Extent>,
        depth: usize,
    ) -> Result<(), InspectError> {
        if depth > MAX_CONTINUATIONS {
            return Err(InspectError::NotAnImage);
        }
        let step = if long { 16 } else { 8 };
        for ad in ads.chunks_exact(step) {
            let word = le32(ad, 0);
            let (kind, len) = (word >> 30, (word & 0x3FFF_FFFF) as u64);
            if len == 0 {
                break;
            }
            let lbn = le32(ad, 4);
            let partition = if long { le16(ad, 8) } else { file_partition };
            match kind {
                // Recorded and allocated.
                0 => out.push(Extent {
                    offset: Some((self.partition_start(partition)? + lbn as u64) * BLOCK),
                    len,
                }),
                // Allocated but never recorded, or not allocated: reads as zeros.
                1 | 2 => out.push(Extent { offset: None, len }),
                // The next extent of allocation descriptors.
                _ => {
                    let at = (self.partition_start(partition)? + lbn as u64) * BLOCK;
                    let mut header = vec![0u8; len.min(MAX_STRUCTURE_BYTES) as usize];
                    read_exact_at(file, &mut header, at)?;
                    if header.len() < 24 || tag_id(&header) != TAG_ALLOCATION_EXTENTS {
                        return Err(InspectError::NotAnImage);
                    }
                    let inner = le32(&header, 20) as usize;
                    let inner = header.get(24..24 + inner).ok_or(InspectError::NotAnImage)?;
                    self.parse_descriptors(file, inner, long, file_partition, out, depth + 1)?;
                }
            }
        }
        Ok(())
    }

    fn read_data(&self, file: &File, entry: &FileEntry) -> Result<Vec<u8>, InspectError> {
        match &entry.data {
            Data::Inline(bytes) => Ok(bytes.clone()),
            Data::Extents(extents) => {
                let mut data = Vec::new();
                let mut left = entry.size.min(MAX_STRUCTURE_BYTES);
                for extent in extents {
                    if left == 0 {
                        break;
                    }
                    let take = extent.len.min(left);
                    let start = data.len();
                    data.resize(start + take as usize, 0);
                    if let Some(offset) = extent.offset {
                        read_exact_at(file, &mut data[start..], offset)?;
                    }
                    left -= take;
                }
                Ok(data)
            }
        }
    }
}

/// Decodes an OSTA compressed unicode name: a compression id (8 or 16 bits per character).
fn decode_name(id: &[u8]) -> String {
    match id.split_first() {
        Some((8, rest)) => rest.iter().map(|&b| b as char).collect(),
        Some((16, rest)) => {
            let units: Vec<u16> = rest
                .as_chunks::<2>()
                .0
                .iter()
                .map(|c| u16::from_be_bytes(*c))
                .collect();
            String::from_utf16_lossy(&units)
        }
        _ => String::new(),
    }
}

/// A fixed-size `dstring`: compressed name followed by its length in the last byte.
fn dstring(field: &[u8]) -> Option<String> {
    let len = *field.last()? as usize;
    let name = decode_name(field.get(..len.min(field.len() - 1))?);
    let name = name.trim_end().to_string();
    (!name.is_empty()).then_some(name)
}
