//! ISO 9660 directory records (no Joliet, no Rock Ridge).

use std::fs::File;

use super::positioned::read_exact_at;
use super::tree::{Entry, Extent, Location};
use super::InspectError;

pub(super) const SECTOR: u64 = 2048;
const PVD_OFFSET: u64 = 16 * SECTOR;
/// Directories bigger than this are not read.
const MAX_DIRECTORY_BYTES: u32 = 1 << 20;

pub(super) struct Iso {
    pub label: Option<String>,
    pub root: Entry,
}

/// Reads the primary volume descriptor, `None` when there is none.
pub(super) fn open(file: &File, size_bytes: u64) -> Result<Option<Iso>, InspectError> {
    if size_bytes < PVD_OFFSET + SECTOR {
        return Ok(None);
    }
    let mut pvd = [0u8; SECTOR as usize];
    read_exact_at(file, &mut pvd, PVD_OFFSET)?;
    if &pvd[1..6] != b"CD001" || pvd[0] != 1 {
        return Ok(None);
    }
    let label = Some(String::from_utf8_lossy(&pvd[40..72]).trim_end().to_string())
        .filter(|l| !l.is_empty());
    let root = parse_record(&pvd[156..190]).ok_or(InspectError::NotAnImage)?;

    Ok(Some(Iso { label, root }))
}

pub(super) fn read_dir(file: &File, dir: &Entry) -> Result<Vec<Entry>, InspectError> {
    let Location::Iso { extent } = dir.location else {
        return Ok(Vec::new());
    };
    let size = dir.size as u32;
    if !dir.is_dir || size == 0 || size > MAX_DIRECTORY_BYTES {
        return Ok(Vec::new());
    }
    let mut data = vec![0u8; size as usize];
    read_exact_at(file, &mut data, extent as u64 * SECTOR)?;

    let mut entries = Vec::new();
    let mut offset = 0usize;
    while offset < data.len() {
        let len = data[offset] as usize;
        if len == 0 {
            // Records never cross a sector boundary: skip the padding.
            offset = (offset / SECTOR as usize + 1) * SECTOR as usize;
            continue;
        }
        let Some(record) = data.get(offset..offset + len) else {
            break;
        };
        if let Some(entry) = parse_record(record) {
            if !entry.name.is_empty() {
                entries.push(entry);
            }
        }
        offset += len;
    }
    Ok(entries)
}

pub(super) fn extents(entry: &Entry) -> Vec<Extent> {
    match entry.location {
        Location::Iso { extent } => vec![Extent {
            offset: Some(extent as u64 * SECTOR),
            len: entry.size,
        }],
        _ => Vec::new(),
    }
}

fn parse_record(r: &[u8]) -> Option<Entry> {
    if r.len() < 34 {
        return None;
    }
    let id_len = r[32] as usize;
    let id = r.get(33..33 + id_len)?;
    let extent = le32(&r[2..6]);
    let size = le32(&r[10..14]) as u64;
    // `.` (0) and `..` (1) are not real names.
    let name = if id == [0] || id == [1] {
        String::new()
    } else {
        String::from_utf8_lossy(id)
            .split(';')
            .next()
            .unwrap_or("")
            .trim_end_matches('.')
            .to_string()
    };
    Some(Entry {
        name,
        is_dir: r[25] & 2 != 0 || id == [0] || id == [1],
        size,
        location: Location::Iso { extent },
    })
}

fn le32(b: &[u8]) -> u32 {
    u32::from_le_bytes([b[0], b[1], b[2], b[3]])
}
