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

// ---------------------------------------------------------------------------------------
// Richer fixtures: a file tree with real content, ISO 9660 plus an optional UDF volume (as in
// Windows installers), and synthetic WIM files.
// ---------------------------------------------------------------------------------------

pub enum Node {
    Dir(&'static str, Vec<Node>),
    /// A file with its content; `declared` overrides the recorded size when the content is not
    /// stored (to model files over 4 GiB without writing them).
    File {
        name: &'static str,
        data: Vec<u8>,
        declared: Option<u64>,
    },
}

pub fn file(name: &'static str, data: &[u8]) -> Node {
    Node::File {
        name,
        data: data.to_vec(),
        declared: None,
    }
}

pub fn phantom(name: &'static str, declared: u64) -> Node {
    Node::File {
        name,
        data: Vec::new(),
        declared: Some(declared),
    }
}

pub struct ImageSpec {
    pub label: &'static str,
    pub root: Vec<Node>,
    pub udf: bool,
    pub hybrid: bool,
}

const UDF_PARTITION_START: u32 = 264;
const DATA_START_SECTOR: u32 = 564;

fn put_tag(b: &mut [u8], id: u16, location: u32) {
    b[0..2].copy_from_slice(&id.to_le_bytes());
    b[2..4].copy_from_slice(&2u16.to_le_bytes());
    b[12..16].copy_from_slice(&location.to_le_bytes());
}

fn long_ad(b: &mut [u8], at: usize, len: u32, lbn: u32) {
    b[at..at + 4].copy_from_slice(&len.to_le_bytes());
    b[at + 4..at + 8].copy_from_slice(&lbn.to_le_bytes());
}

struct Placed {
    name: &'static str,
    is_dir: bool,
    size: u64,
    /// Data sectors (absolute) for files, directory sector for ISO directories.
    sector: u32,
    /// Real bytes stored, `None` for phantoms.
    stored: bool,
    children: Vec<usize>,
    udf_lbn: u32,
    udf_data_lbn: u32,
    data: Vec<u8>,
}

fn place(
    nodes: &[Node],
    out: &mut Vec<Placed>,
    next_dir_sector: &mut u32,
    next_data_sector: &mut u32,
    next_lbn: &mut u32,
) -> Vec<usize> {
    let mut ids = Vec::new();
    for n in nodes {
        let id = out.len();
        ids.push(id);
        match n {
            Node::Dir(name, kids) => {
                out.push(Placed {
                    name,
                    is_dir: true,
                    size: 2048,
                    sector: *next_dir_sector,
                    stored: true,
                    children: Vec::new(),
                    udf_lbn: *next_lbn,
                    udf_data_lbn: *next_lbn + 1,
                    data: Vec::new(),
                });
                *next_dir_sector += 1;
                *next_lbn += 2;
                let children = place(kids, out, next_dir_sector, next_data_sector, next_lbn);
                out[id].children = children;
            }
            Node::File {
                name,
                data,
                declared,
            } => {
                let size = declared.unwrap_or(data.len() as u64);
                out.push(Placed {
                    name,
                    is_dir: false,
                    size,
                    sector: *next_data_sector,
                    stored: declared.is_none(),
                    children: Vec::new(),
                    udf_lbn: *next_lbn,
                    udf_data_lbn: *next_data_sector - UDF_PARTITION_START,
                    data: data.clone(),
                });
                *next_lbn += 1;
                *next_data_sector += size.div_ceil(2048).max(1) as u32;
            }
        }
    }
    ids
}

pub fn build_image(spec: &ImageSpec) -> Vec<u8> {
    // Index 0 is the root directory.
    let mut placed = vec![Placed {
        name: "",
        is_dir: true,
        size: 2048,
        sector: 21,
        stored: true,
        children: Vec::new(),
        udf_lbn: 1,
        udf_data_lbn: 2,
        data: Vec::new(),
    }];
    let (mut dir_sector, mut data_sector, mut lbn) = (22u32, DATA_START_SECTOR, 3u32);
    let top = place(
        &spec.root,
        &mut placed,
        &mut dir_sector,
        &mut data_sector,
        &mut lbn,
    );
    placed[0].children = top;
    assert!(dir_sector <= 256 && lbn < 300, "fixture metadata too large");

    let stored_end = placed
        .iter()
        .filter(|p| !p.is_dir && p.stored)
        .map(|p| p.sector + (p.size.div_ceil(2048).max(1) as u32))
        .max()
        .unwrap_or(0)
        .max(if spec.udf { 270 } else { dir_sector });
    let mut img = vec![0u8; stored_end as usize * 2048];
    let sector = |_img: &mut Vec<u8>, s: u32| -> std::ops::Range<usize> {
        s as usize * 2048..(s as usize + 1) * 2048
    };

    // --- ISO 9660 ---
    let pvd = sector(&mut img, 16);
    let pvd = &mut img[pvd];
    pvd[0] = 1;
    pvd[1..6].copy_from_slice(b"CD001");
    pvd[6] = 1;
    let mut l = [b' '; 32];
    l[..spec.label.len()].copy_from_slice(spec.label.as_bytes());
    pvd[40..72].copy_from_slice(&l);
    pvd[80..88].copy_from_slice(&both_endian_u32(stored_end));
    pvd[156..156 + 34].copy_from_slice(&record(&[0], 21, 2048, true)[..34]);
    let term = sector(&mut img, 17);
    img[term][..7].copy_from_slice(&[255, b'C', b'D', b'0', b'0', b'1', 1]);
    if spec.udf {
        for (s, id) in [(18, b"BEA01"), (19, b"NSR02"), (20, b"TEA01")] {
            let r = sector(&mut img, s);
            img[r][1..6].copy_from_slice(id);
        }
    }
    for i in 0..placed.len() {
        if !placed[i].is_dir {
            continue;
        }
        let parent = placed
            .iter()
            .position(|p| p.children.contains(&i))
            .unwrap_or(0);
        let mut entries = Vec::new();
        for &c in &placed[i].children {
            let p = &placed[c];
            let name = if p.is_dir {
                p.name.to_uppercase()
            } else {
                format!("{};1", p.name.to_uppercase())
            };
            entries.push(record(
                name.as_bytes(),
                p.sector,
                (p.size & 0xFFFF_FFFF) as u32,
                p.is_dir,
            ));
        }
        let d = directory(&entries, placed[i].sector, placed[parent].sector);
        let r = sector(&mut img, placed[i].sector);
        img[r].copy_from_slice(&d);
    }
    for p in placed.iter().filter(|p| !p.is_dir && p.stored) {
        let at = p.sector as usize * 2048;
        img[at..at + p.data.len()].copy_from_slice(&p.data);
    }

    if spec.udf {
        let at = |lbn: u32| (UDF_PARTITION_START + lbn) as usize * 2048;
        // Anchor and volume descriptor sequence (257..=260).
        let r = sector(&mut img, 256);
        put_tag(&mut img[r.clone()], 2, 256);
        img[r.start + 16..r.start + 20].copy_from_slice(&(4u32 * 2048).to_le_bytes());
        img[r.start + 20..r.start + 24].copy_from_slice(&257u32.to_le_bytes());
        let r = sector(&mut img, 257);
        put_tag(&mut img[r.clone()], 1, 257);
        let name = spec.label.as_bytes();
        img[r.start + 24] = 8;
        img[r.start + 25..r.start + 25 + name.len()].copy_from_slice(name);
        img[r.start + 24 + 31] = name.len() as u8 + 1;
        let r = sector(&mut img, 258);
        put_tag(&mut img[r.clone()], 5, 258);
        img[r.start + 22..r.start + 24].copy_from_slice(&0u16.to_le_bytes());
        img[r.start + 188..r.start + 192].copy_from_slice(&UDF_PARTITION_START.to_le_bytes());
        let r = sector(&mut img, 259);
        put_tag(&mut img[r.clone()], 6, 259);
        img[r.start + 212..r.start + 216].copy_from_slice(&2048u32.to_le_bytes());
        long_ad(&mut img[r.clone()], 248, 2048, 0);
        img[r.start + 264..r.start + 268].copy_from_slice(&6u32.to_le_bytes());
        img[r.start + 268..r.start + 272].copy_from_slice(&1u32.to_le_bytes());
        img[r.start + 440..r.start + 446].copy_from_slice(&[1, 6, 0, 0, 0, 0]);
        let r = sector(&mut img, 260);
        put_tag(&mut img[r], 8, 260);
        // File set descriptor, then one file entry per node.
        let o = at(0);
        put_tag(&mut img[o..o + 2048], 256, 0);
        long_ad(&mut img[o..o + 2048], 400, 2048, 1);

        for i in 0..placed.len() {
            let p = &placed[i];
            let o = at(p.udf_lbn);
            let fe = &mut img[o..o + 2048];
            put_tag(fe, 261, p.udf_lbn);
            fe[16 + 11] = if p.is_dir { 4 } else { 5 };
            fe[16 + 18..16 + 20].copy_from_slice(&0u16.to_le_bytes());
            let info = if p.is_dir {
                fid_len(&placed, i) as u64
            } else {
                p.size
            };
            fe[56..64].copy_from_slice(&info.to_le_bytes());
            // Allocation descriptors (short_ad): split in extents below 1 GiB.
            let mut ads = Vec::new();
            if p.is_dir {
                ads.extend((info as u32).to_le_bytes());
                ads.extend(p.udf_data_lbn.to_le_bytes());
            } else {
                let mut left = p.size;
                let mut lbn_at = p.udf_data_lbn;
                while left > 0 {
                    let take = left.min(0x3FFF_F800);
                    ads.extend((take as u32).to_le_bytes());
                    ads.extend(lbn_at.to_le_bytes());
                    lbn_at += (take / 2048) as u32;
                    left -= take;
                }
            }
            fe[172..176].copy_from_slice(&(ads.len() as u32).to_le_bytes());
            fe[176..176 + ads.len()].copy_from_slice(&ads);

            if p.is_dir {
                let parent = placed
                    .iter()
                    .position(|q| q.children.contains(&i))
                    .unwrap_or(0);
                let mut fids = Vec::new();
                fids.extend(fid(true, "", placed[parent].udf_lbn, 2048));
                for &c in &p.children {
                    let q = &placed[c];
                    fids.extend(fid(false, q.name, q.udf_lbn, 2048));
                }
                let o = at(p.udf_data_lbn);
                img[o..o + fids.len()].copy_from_slice(&fids);
            }
        }
    }

    if spec.hybrid {
        img[446 + 4] = 0x17;
        img[446 + 12..446 + 16].copy_from_slice(&(stored_end * 4).to_le_bytes());
        img[510] = 0x55;
        img[511] = 0xAA;
    }
    img
}

fn fid(parent: bool, name: &str, lbn: u32, _len: u32) -> Vec<u8> {
    let encoded: Vec<u8> = if parent {
        Vec::new()
    } else {
        std::iter::once(8u8).chain(name.bytes()).collect()
    };
    let total = (38 + encoded.len() + 3) & !3;
    let mut b = vec![0u8; total];
    put_tag(&mut b, 257, 0);
    b[16..18].copy_from_slice(&1u16.to_le_bytes());
    b[18] = if parent { 0x0A } else { 0 };
    b[19] = encoded.len() as u8;
    long_ad(&mut b, 20, 2048, lbn);
    b[38..38 + encoded.len()].copy_from_slice(&encoded);
    b
}

fn fid_len(placed: &[Placed], dir: usize) -> usize {
    let mut n = fid(true, "", 0, 0).len();
    for &c in &placed[dir].children {
        n += fid(false, placed[c].name, 0, 0).len();
    }
    n
}

// --- WIM ---

pub const WIM_HEADER: usize = 208;

fn reshdr(size: u64, flags: u8, offset: u64, original: u64) -> [u8; 24] {
    let mut r = [0u8; 24];
    r[..8].copy_from_slice(&(size | ((flags as u64) << 56)).to_le_bytes());
    r[8..16].copy_from_slice(&offset.to_le_bytes());
    r[16..24].copy_from_slice(&original.to_le_bytes());
    r
}

/// An uncompressed WIM with one image: `metadata` is its metadata resource, `blobs` the file
/// contents. Blob `i` is hashed as 20 bytes of `i + 1`.
pub fn build_wim(metadata: &[u8], blobs: &[Vec<u8>]) -> Vec<u8> {
    let xml: Vec<u8> = "<WIM><IMAGE INDEX=\"1\"/></WIM>"
        .encode_utf16()
        .flat_map(|u| u.to_le_bytes())
        .collect();
    let mut wim = vec![0u8; WIM_HEADER];
    let meta_at = wim.len() as u64;
    wim.extend_from_slice(metadata);
    let mut table = Vec::new();
    let mut entry = |hdr: [u8; 24], refs: u32, hash_seed: u8| {
        table.extend_from_slice(&hdr);
        table.extend_from_slice(&1u16.to_le_bytes());
        table.extend_from_slice(&refs.to_le_bytes());
        table.extend_from_slice(&[hash_seed; 20]);
    };
    entry(
        reshdr(metadata.len() as u64, 0x02, meta_at, metadata.len() as u64),
        1,
        0xFF,
    );
    for (i, b) in blobs.iter().enumerate() {
        let at = wim.len() as u64;
        wim.extend_from_slice(b);
        entry(
            reshdr(b.len() as u64, 0, at, b.len() as u64),
            1,
            i as u8 + 1,
        );
    }
    let table_at = wim.len() as u64;
    wim.extend_from_slice(&table);
    let xml_at = wim.len() as u64;
    wim.extend_from_slice(&xml);

    wim[0..8].copy_from_slice(b"MSWIM\0\0\0");
    wim[8..12].copy_from_slice(&(WIM_HEADER as u32).to_le_bytes());
    wim[12..16].copy_from_slice(&0x10D00u32.to_le_bytes());
    wim[16..20].copy_from_slice(&0u32.to_le_bytes());
    wim[20..24].copy_from_slice(&32768u32.to_le_bytes());
    wim[24..40].copy_from_slice(&[7u8; 16]);
    wim[40..42].copy_from_slice(&1u16.to_le_bytes());
    wim[42..44].copy_from_slice(&1u16.to_le_bytes());
    wim[44..48].copy_from_slice(&1u32.to_le_bytes());
    wim[48..72].copy_from_slice(&reshdr(table.len() as u64, 0, table_at, table.len() as u64));
    wim[72..96].copy_from_slice(&reshdr(xml.len() as u64, 0, xml_at, xml.len() as u64));
    wim[96..120].copy_from_slice(&reshdr(
        metadata.len() as u64,
        0x02,
        meta_at,
        metadata.len() as u64,
    ));
    wim[120..124].copy_from_slice(&1u32.to_le_bytes());
    wim
}

/// A parsed WIM part, read independently from the code under test.
pub struct WimPart {
    pub part_number: u16,
    pub total_parts: u16,
    pub guid: [u8; 16],
    pub flags: u32,
    pub image_count: u32,
    pub xml: Vec<u8>,
    /// `(flags, hash seed byte, content)` of each lookup table entry, content read from the part.
    pub blobs: Vec<(u8, u8, Vec<u8>)>,
    pub entry_parts: Vec<u16>,
    pub boot_metadata: ([u8; 24], Vec<u8>),
}

pub fn parse_wim_part(wim: &[u8]) -> WimPart {
    assert_eq!(&wim[0..8], b"MSWIM\0\0\0");
    assert_eq!(u32::from_le_bytes(wim[8..12].try_into().unwrap()), 208);
    let rd = |at: usize| {
        let word = u64::from_le_bytes(wim[at..at + 8].try_into().unwrap());
        let offset = u64::from_le_bytes(wim[at + 8..at + 16].try_into().unwrap());
        (word & 0x00FF_FFFF_FFFF_FFFF, (word >> 56) as u8, offset)
    };
    let (tsize, _, toffset) = rd(48);
    let (xsize, _, xoffset) = rd(72);
    let (bsize, _, boffset) = rd(96);
    let table = &wim[toffset as usize..(toffset + tsize) as usize];
    assert_eq!(table.len() % 50, 0);
    let mut blobs = Vec::new();
    let mut entry_parts = Vec::new();
    for e in table.as_chunks::<50>().0 {
        let word = u64::from_le_bytes(e[0..8].try_into().unwrap());
        let (size, flags) = (word & 0x00FF_FFFF_FFFF_FFFF, (word >> 56) as u8);
        let offset = u64::from_le_bytes(e[8..16].try_into().unwrap());
        entry_parts.push(u16::from_le_bytes([e[24], e[25]]));
        blobs.push((
            flags,
            e[30],
            wim[offset as usize..(offset + size) as usize].to_vec(),
        ));
    }
    WimPart {
        part_number: u16::from_le_bytes([wim[40], wim[41]]),
        total_parts: u16::from_le_bytes([wim[42], wim[43]]),
        guid: wim[24..40].try_into().unwrap(),
        flags: u32::from_le_bytes(wim[16..20].try_into().unwrap()),
        image_count: u32::from_le_bytes(wim[44..48].try_into().unwrap()),
        xml: wim[xoffset as usize..(xoffset + xsize) as usize].to_vec(),
        blobs,
        entry_parts,
        boot_metadata: (
            wim[96..120].try_into().unwrap(),
            wim[boffset as usize..(boffset + bsize) as usize].to_vec(),
        ),
    }
}

/// Deterministic pseudo-random bytes.
pub fn noise(len: usize, seed: u8) -> Vec<u8> {
    let mut x = seed as u32 + 1;
    (0..len)
        .map(|_| {
            x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (x >> 24) as u8
        })
        .collect()
}
