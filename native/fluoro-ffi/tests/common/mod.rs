#![allow(dead_code)] // shared by several test crates; each uses a subset

//! Builders for tiny synthetic Images (ISO 9660 level 1, optional MBR hybrid boot record).

use std::path::{Path, PathBuf};

const SECTOR: usize = 2048;

pub struct FixtureFile {
    pub dir: &'static str, // "" for root, otherwise a single top level directory
    pub name: &'static str,
    pub size: u32,
}

fn both_endian_u32(v: u32) -> [u8; 8] {
    let mut b = [0u8; 8];
    b[..4].copy_from_slice(&v.to_le_bytes());
    b[4..].copy_from_slice(&v.to_be_bytes());
    b
}

fn record(name: &[u8], extent: u32, size: u32, is_dir: bool) -> Vec<u8> {
    let mut len = 33 + name.len();
    if len % 2 == 1 {
        len += 1;
    }
    let mut r = vec![0u8; len];
    r[0] = len as u8;
    r[2..10].copy_from_slice(&both_endian_u32(extent));
    r[10..18].copy_from_slice(&both_endian_u32(size));
    r[25] = if is_dir { 2 } else { 0 };
    r[28..30].copy_from_slice(&1u16.to_le_bytes());
    r[30..32].copy_from_slice(&1u16.to_be_bytes());
    r[32] = name.len() as u8;
    r[33..33 + name.len()].copy_from_slice(name);
    r
}

fn directory(entries: &[Vec<u8>], self_extent: u32, parent_extent: u32) -> Vec<u8> {
    let mut d = Vec::new();
    d.extend(record(&[0], self_extent, SECTOR as u32, true));
    d.extend(record(&[1], parent_extent, SECTOR as u32, true));
    for e in entries {
        d.extend(e);
    }
    d.resize(SECTOR, 0);
    d
}

/// Builds an ISO 9660 image with the given files (contents are not stored; the sizes are
/// recorded in the directory records) and an optional MBR hybrid boot record.
pub fn build_iso(label: &str, files: &[FixtureFile], hybrid: bool) -> Vec<u8> {
    let root_extent = 18u32;
    let mut next_extent = 19u32;
    let mut root_entries = Vec::new();
    let mut subdirs: Vec<(&str, u32, Vec<Vec<u8>>)> = Vec::new();
    for f in files {
        let rec = record(format!("{};1", f.name).as_bytes(), 100, f.size, false);
        if f.dir.is_empty() {
            root_entries.push(rec);
        } else if let Some(s) = subdirs.iter_mut().find(|s| s.0 == f.dir) {
            s.2.push(rec);
        } else {
            subdirs.push((f.dir, next_extent, vec![rec]));
            next_extent += 1;
        }
    }
    for (name, extent, _) in &subdirs {
        root_entries.push(record(name.as_bytes(), *extent, SECTOR as u32, true));
    }

    let total_sectors = next_extent as usize;
    let mut img = vec![0u8; total_sectors * SECTOR];

    let pvd = &mut img[16 * SECTOR..17 * SECTOR];
    pvd[0] = 1;
    pvd[1..6].copy_from_slice(b"CD001");
    pvd[6] = 1;
    let mut l = [b' '; 32];
    l[..label.len()].copy_from_slice(label.as_bytes());
    pvd[40..72].copy_from_slice(&l);
    pvd[80..88].copy_from_slice(&both_endian_u32(total_sectors as u32));
    pvd[156..156 + 34].copy_from_slice(&record(&[0], root_extent, SECTOR as u32, true)[..34]);

    let term = &mut img[17 * SECTOR..18 * SECTOR];
    term[0] = 255;
    term[1..6].copy_from_slice(b"CD001");
    term[6] = 1;

    let root = directory(&root_entries, root_extent, root_extent);
    img[18 * SECTOR..19 * SECTOR].copy_from_slice(&root);
    for (_, extent, entries) in &subdirs {
        let d = directory(entries, *extent, root_extent);
        let o = *extent as usize * SECTOR;
        img[o..o + SECTOR].copy_from_slice(&d);
    }

    if hybrid {
        img[446 + 4] = 0x17; // partition type of the first MBR entry
        img[446 + 12..446 + 16].copy_from_slice(&(total_sectors as u32 * 4).to_le_bytes());
        img[510] = 0x55;
        img[511] = 0xAA;
    }
    img
}

pub fn windows_iso() -> Vec<u8> {
    build_iso(
        "CCCOMA_X64FRE_EN-US_DV9",
        &[
            FixtureFile {
                dir: "",
                name: "BOOTMGR",
                size: 400_000,
            },
            FixtureFile {
                dir: "SOURCES",
                name: "BOOT.WIM",
                size: 500_000,
            },
            FixtureFile {
                dir: "SOURCES",
                name: "INSTALL.ESD",
                size: 4_000_000_000,
            },
        ],
        false,
    )
}

pub fn linux_hybrid_iso() -> Vec<u8> {
    build_iso(
        "UBUNTU_24_04",
        &[FixtureFile {
            dir: "",
            name: "README.TXT",
            size: 10,
        }],
        true,
    )
}

pub fn plain_iso() -> Vec<u8> {
    build_iso(
        "DATA_DISC",
        &[FixtureFile {
            dir: "",
            name: "README.TXT",
            size: 10,
        }],
        false,
    )
}

pub fn write_fixture(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, bytes).unwrap();
    p
}

pub fn temp_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("fluoro-test-{}-{}", tag, std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}
