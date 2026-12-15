//! A write-once FAT32 filesystem writer.
//!
//! Extract formats a blank Drive and copies an Image onto it: no file is ever deleted, grown
//! or read back. That allows a much simpler (and faster) design than a general FAT library:
//! every file gets one contiguous run of clusters, the FAT lives in memory and is written once
//! at the end, and directories are laid out after all the file data when the volume is
//! finished. Names get long file name entries and unique `NAME~N` short names, like Windows.

use std::cell::RefCell;
use std::collections::HashSet;
use std::io::{self, Seek, SeekFrom, Write};
use std::rc::Rc;
use std::time::SystemTime;

use super::ms_sys;
use super::partition::PartitionView;

const SECTOR: u64 = 512;
const RESERVED_SECTORS: u64 = 32;
const FSINFO_SECTOR: u64 = 1;
const BACKUP_BOOT_SECTOR: u64 = 6;
const ROOT_CLUSTER: u32 = 2;
const FIRST_DATA_CLUSTER: u32 = 3;
const END_OF_CHAIN: u32 = 0x0FFF_FFFF;
const MIN_FAT32_CLUSTERS: u64 = 65_525;
const MAX_FAT32_CLUSTERS: u64 = 0x0FFF_FFF5;
const ENTRY: usize = 32;

const ATTR_VOLUME: u8 = 0x08;
const ATTR_DIRECTORY: u8 = 0x10;
const ATTR_ARCHIVE: u8 = 0x20;
const ATTR_LONG_NAME: u8 = 0x0F;

/// Handle of a directory of the volume being written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DirId(usize);

pub(super) const ROOT: DirId = DirId(0);

struct Directory {
    /// Directory entries of the children (the `.` and `..` entries are added at the end).
    entries: Vec<u8>,
    long_names: HashSet<String>,
    short_names: HashSet<[u8; 11]>,
    /// Where this directory is listed in its parent: `(parent, byte offset of the short entry)`.
    listed_in: Option<(usize, usize)>,
    parent: usize,
    first_cluster: u32,
}

impl Directory {
    fn new(parent: usize, listed_in: Option<(usize, usize)>) -> Self {
        Self {
            entries: Vec::new(),
            long_names: HashSet::new(),
            short_names: HashSet::new(),
            listed_in,
            parent,
            first_cluster: 0,
        }
    }
}

pub(super) struct Fat32<S: Write + Seek> {
    io: S,
    sectors_per_cluster: u64,
    fat_sectors: u64,
    total_sectors: u64,
    cluster_count: u64,
    /// Byte offset of the data area (cluster 2) inside the partition.
    data_start: u64,
    /// FAT entries by cluster number, only up to the last allocated cluster.
    fat: Vec<u32>,
    next_free: u32,
    directories: Vec<Directory>,
    volume_id: u32,
    label: [u8; 11],
    hidden_sectors: u32,
    timestamp: (u16, u16),
}

impl<S: Write + Seek> Fat32<S> {
    /// Writes the boot sectors of a FAT32 filesystem over `partition_sectors` sectors and
    /// returns the volume, ready to take files.
    pub(super) fn format(
        mut io: S,
        partition_sectors: u64,
        hidden_sectors: u32,
        label: &str,
        volume_id: u32,
    ) -> io::Result<Self> {
        let total_sectors = partition_sectors.min(u32::MAX as u64);
        let sectors_per_cluster = cluster_sectors(total_sectors);
        let tmp1 = total_sectors.saturating_sub(RESERVED_SECTORS);
        let tmp2 = (256 * sectors_per_cluster + 2) / 2;
        let fat_sectors = tmp1.div_ceil(tmp2);
        let data_sectors = tmp1.saturating_sub(2 * fat_sectors);
        let cluster_count = data_sectors / sectors_per_cluster;
        if !(MIN_FAT32_CLUSTERS..=MAX_FAT32_CLUSTERS).contains(&cluster_count) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the Drive is too small for a FAT32 filesystem",
            ));
        }

        let mut label_bytes = [b' '; 11];
        for (slot, byte) in label_bytes.iter_mut().zip(label.bytes()) {
            *slot = byte;
        }
        let mut volume = Self {
            data_start: (RESERVED_SECTORS + 2 * fat_sectors) * SECTOR,
            io: {
                // Zero the reserved area first: the boot sectors are written over it.
                io.seek(SeekFrom::Start(0))?;
                io.write_all(&vec![0u8; (RESERVED_SECTORS * SECTOR) as usize])?;
                io
            },
            sectors_per_cluster,
            fat_sectors,
            total_sectors,
            cluster_count,
            fat: vec![0, 0, END_OF_CHAIN],
            next_free: FIRST_DATA_CLUSTER,
            directories: vec![Directory::new(0, None)],
            volume_id,
            label: label_bytes,
            hidden_sectors,
            timestamp: dos_timestamp(SystemTime::now()),
        };
        let boot = volume.boot_sector();
        volume.write_at(0, &boot)?;
        volume.write_at(BACKUP_BOOT_SECTOR * SECTOR, &boot)?;
        Ok(volume)
    }

    /// Makes the volume bootable by BIOS firmware: the Windows boot record, which finds
    /// `bootmgr` in the root directory and runs it. The BPB written by `format` stays; the
    /// record's code and its next stages (sectors 1 to 2 and 12 of the reserved area) go
    /// over the zeroed reserved sectors, as ms-sys' `write_fat_32_pe_br` does.
    pub(super) fn install_bios_boot_record(&mut self) -> io::Result<()> {
        self.write_at(0, &ms_sys::FAT32_PE_0X0)?;
        self.write_at(0x52, &ms_sys::FAT32_PE_0X52)?;
        self.write_at(0x3f0, &ms_sys::FAT32_PE_0X3F0)?;
        self.write_at(0x1800, &ms_sys::FAT32_PE_0X1800)
    }

    fn cluster_bytes(&self) -> u64 {
        self.sectors_per_cluster * SECTOR
    }

    fn cluster_offset(&self, cluster: u32) -> u64 {
        self.data_start + (cluster as u64 - 2) * self.cluster_bytes()
    }

    fn write_at(&mut self, offset: u64, data: &[u8]) -> io::Result<()> {
        self.io.seek(SeekFrom::Start(offset))?;
        self.io.write_all(data)
    }

    fn boot_sector(&self) -> [u8; SECTOR as usize] {
        let mut b = [0u8; SECTOR as usize];
        b[0..3].copy_from_slice(&[0xEB, 0x58, 0x90]);
        b[3..11].copy_from_slice(b"MSWIN4.1");
        b[11..13].copy_from_slice(&(SECTOR as u16).to_le_bytes());
        b[13] = self.sectors_per_cluster as u8;
        b[14..16].copy_from_slice(&(RESERVED_SECTORS as u16).to_le_bytes());
        b[16] = 2;
        b[21] = 0xF8;
        b[24..26].copy_from_slice(&63u16.to_le_bytes());
        b[26..28].copy_from_slice(&255u16.to_le_bytes());
        b[28..32].copy_from_slice(&self.hidden_sectors.to_le_bytes());
        b[32..36].copy_from_slice(&(self.total_sectors as u32).to_le_bytes());
        b[36..40].copy_from_slice(&(self.fat_sectors as u32).to_le_bytes());
        b[44..48].copy_from_slice(&ROOT_CLUSTER.to_le_bytes());
        b[48..50].copy_from_slice(&(FSINFO_SECTOR as u16).to_le_bytes());
        b[50..52].copy_from_slice(&(BACKUP_BOOT_SECTOR as u16).to_le_bytes());
        b[64] = 0x80;
        b[66] = 0x29;
        b[67..71].copy_from_slice(&self.volume_id.to_le_bytes());
        b[71..82].copy_from_slice(&self.label);
        b[82..90].copy_from_slice(b"FAT32   ");
        b[510] = 0x55;
        b[511] = 0xAA;
        b
    }

    /// Lists a new directory in `parent`.
    pub(super) fn create_dir(&mut self, parent: DirId, name: &str) -> io::Result<DirId> {
        let id = self.directories.len();
        let offset = self.add_entry(parent, name, ATTR_DIRECTORY, 0, 0)?;
        self.directories
            .push(Directory::new(parent.0, Some((parent.0, offset))));
        Ok(DirId(id))
    }

    /// Lists a new file of `size` bytes in `parent` and reserves its clusters; the returned
    /// sink takes exactly `size` bytes. Takes the shared volume so the sink can outlive the
    /// borrow that created it (a closure hands sinks out one after the other).
    pub(super) fn create_file(
        volume: &Rc<RefCell<Self>>,
        parent: DirId,
        name: &str,
        size: u64,
    ) -> io::Result<FileSink<S>> {
        let mut this = volume.borrow_mut();
        if size > u32::MAX as u64 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "a file over 4 GiB does not fit FAT32",
            ));
        }
        let clusters = size.div_ceil(this.cluster_bytes());
        let first = this.allocate(clusters)?;
        this.add_entry(parent, name, ATTR_ARCHIVE, first, size as u32)?;
        let offset = if first == 0 {
            0
        } else {
            this.cluster_offset(first)
        };
        Ok(FileSink {
            volume: Rc::clone(volume),
            offset,
            declared: size,
            written: 0,
        })
    }

    /// Reserves `count` contiguous clusters and returns the first (0 for none).
    fn allocate(&mut self, count: u64) -> io::Result<u32> {
        if count == 0 {
            return Ok(0);
        }
        let first = self.next_free;
        let last = first as u64 + count - 1;
        if last > self.cluster_count + 1 {
            return Err(io::Error::new(
                io::ErrorKind::StorageFull,
                "no space left on the Drive",
            ));
        }
        let last = last as u32;
        if self.fat.len() <= last as usize {
            self.fat.resize(last as usize + 1, 0);
        }
        for cluster in first..last {
            self.fat[cluster as usize] = cluster + 1;
        }
        self.fat[last as usize] = END_OF_CHAIN;
        self.next_free = last + 1;
        Ok(first)
    }

    /// Appends the directory entries of one name; returns the offset of the short entry.
    fn add_entry(
        &mut self,
        dir: DirId,
        name: &str,
        attributes: u8,
        first_cluster: u32,
        size: u32,
    ) -> io::Result<usize> {
        let timestamp = self.timestamp;
        let directory = &mut self.directories[dir.0];
        if name.is_empty() || name.len() > 255 || !directory.long_names.insert(name.to_lowercase())
        {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("cannot list {name:?}: empty, too long or already there"),
            ));
        }
        let (short, nt_flags, needs_long_name) = short_name(name, &mut directory.short_names);
        if needs_long_name {
            let checksum = short.iter().fold(0u8, |sum, &b| {
                (if sum & 1 != 0 { 0x80u8 } else { 0 })
                    .wrapping_add(sum >> 1)
                    .wrapping_add(b)
            });
            let units: Vec<u16> = name.encode_utf16().collect();
            let pieces = units.len().div_ceil(13);
            for index in (0..pieces).rev() {
                let mut entry = [0u8; ENTRY];
                entry[0] = (index as u8 + 1) | if index == pieces - 1 { 0x40 } else { 0 };
                entry[11] = ATTR_LONG_NAME;
                entry[13] = checksum;
                for slot in 0..13 {
                    let unit = match (index * 13 + slot).cmp(&units.len()) {
                        std::cmp::Ordering::Less => units[index * 13 + slot],
                        std::cmp::Ordering::Equal => 0x0000,
                        std::cmp::Ordering::Greater => 0xFFFF,
                    };
                    let at = match slot {
                        0..=4 => 1 + slot * 2,
                        5..=10 => 14 + (slot - 5) * 2,
                        _ => 28 + (slot - 11) * 2,
                    };
                    entry[at..at + 2].copy_from_slice(&unit.to_le_bytes());
                }
                directory.entries.extend_from_slice(&entry);
            }
        }
        let offset = directory.entries.len();
        directory.entries.extend_from_slice(&short_entry(
            &short,
            attributes,
            nt_flags,
            first_cluster,
            size,
            timestamp,
        ));
        Ok(offset)
    }

    /// Lays out the directories, writes them, the FATs and the file system information.
    pub(super) fn finish(mut self) -> io::Result<S> {
        // The label is a pseudo entry at the start of the root directory.
        let label = short_entry(&self.label, ATTR_VOLUME, 0, 0, 0, self.timestamp);
        self.directories[0].entries.splice(0..0, label);
        // Entry offsets of directories listed in the root shifted by one entry.
        for directory in &mut self.directories {
            if let Some((0, offset)) = &mut directory.listed_in {
                *offset += ENTRY;
            }
        }

        // Pass 1: every directory gets its clusters.
        for index in 0..self.directories.len() {
            let dot_entries = if index == 0 { 0 } else { 2 * ENTRY };
            let bytes = (dot_entries + self.directories[index].entries.len()) as u64;
            let count = bytes.div_ceil(self.cluster_bytes()).max(1);
            let first = if index == 0 {
                // The root directory has cluster 2; more clusters, if any, come from the end.
                let extra = self.allocate(count - 1)?;
                if extra != 0 {
                    self.fat[ROOT_CLUSTER as usize] = extra;
                }
                ROOT_CLUSTER
            } else {
                self.allocate(count)?
            };
            self.directories[index].first_cluster = first;
        }

        // Pass 2: patch the listings, then write each directory.
        for index in 1..self.directories.len() {
            let (listed, first) = (
                self.directories[index].listed_in,
                self.directories[index].first_cluster,
            );
            if let Some((parent, offset)) = listed {
                let entry = &mut self.directories[parent].entries[offset..offset + ENTRY];
                entry[20..22].copy_from_slice(&((first >> 16) as u16).to_le_bytes());
                entry[26..28].copy_from_slice(&(first as u16).to_le_bytes());
            }
        }
        for index in 0..self.directories.len() {
            let mut bytes = Vec::new();
            if index != 0 {
                let own = self.directories[index].first_cluster;
                let parent = &self.directories[self.directories[index].parent];
                // `..` of a directory in the root points to cluster 0.
                let up = if parent.first_cluster == ROOT_CLUSTER {
                    0
                } else {
                    parent.first_cluster
                };
                bytes.extend(short_entry(
                    b".          ",
                    ATTR_DIRECTORY,
                    0,
                    own,
                    0,
                    self.timestamp,
                ));
                bytes.extend(short_entry(
                    b"..         ",
                    ATTR_DIRECTORY,
                    0,
                    up,
                    0,
                    self.timestamp,
                ));
            }
            bytes.extend_from_slice(&self.directories[index].entries);
            bytes.resize(
                bytes.len().next_multiple_of(self.cluster_bytes() as usize),
                0,
            );
            // Clusters of the directory, following the chain.
            let mut cluster = self.directories[index].first_cluster;
            for chunk in bytes.chunks(self.cluster_bytes() as usize) {
                let at = self.cluster_offset(cluster);
                self.write_at(at, chunk)?;
                cluster = self.fat[cluster as usize];
            }
        }

        // The FATs: entries in memory, zeros for the rest.
        let fat_bytes = (self.fat_sectors * SECTOR) as usize;
        let mut table = vec![0u8; fat_bytes];
        for (cluster, value) in self.fat.iter().enumerate() {
            table[cluster * 4..cluster * 4 + 4].copy_from_slice(&value.to_le_bytes());
        }
        table[0..4].copy_from_slice(&0x0FFF_FFF8u32.to_le_bytes());
        table[4..8].copy_from_slice(&END_OF_CHAIN.to_le_bytes());
        for copy in 0..2 {
            let at = (RESERVED_SECTORS + copy * self.fat_sectors) * SECTOR;
            self.write_at(at, &table)?;
        }

        let used = self.next_free as u64 - FIRST_DATA_CLUSTER as u64 + 1;
        let mut info = [0u8; SECTOR as usize];
        info[0..4].copy_from_slice(&0x4161_5252u32.to_le_bytes());
        info[484..488].copy_from_slice(&0x6141_7272u32.to_le_bytes());
        info[488..492].copy_from_slice(&((self.cluster_count - used) as u32).to_le_bytes());
        info[492..496].copy_from_slice(&self.next_free.to_le_bytes());
        info[508..512].copy_from_slice(&0xAA55_0000u32.to_le_bytes());
        self.write_at(FSINFO_SECTOR * SECTOR, &info)?;
        self.write_at((BACKUP_BOOT_SECTOR + 1) * SECTOR, &info)?;
        self.io.flush()?;

        Ok(self.io)
    }
}

impl Fat32<PartitionView<'_>> {
    /// Pushes everything written so far to the Drive (the end of a phase that reports progress).
    pub(super) fn push(&mut self) -> io::Result<()> {
        self.io.push()
    }
}

/// Receives the bytes of one file, straight to its clusters.
pub(super) struct FileSink<S: Write + Seek> {
    volume: Rc<RefCell<Fat32<S>>>,
    offset: u64,
    declared: u64,
    written: u64,
}

impl<S: Write + Seek> Write for FileSink<S> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let room = (self.declared - self.written) as usize;
        if buf.len() > room {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "more bytes than the file was declared to hold",
            ));
        }
        self.volume
            .borrow_mut()
            .write_at(self.offset + self.written, buf)?;
        self.written += buf.len() as u64;
        Ok(buf.len())
    }

    /// Ends the file: it must have received all its bytes. The rest of its last cluster is
    /// zeroed.
    fn flush(&mut self) -> io::Result<()> {
        if self.written != self.declared {
            return Err(io::Error::new(
                io::ErrorKind::UnexpectedEof,
                "the file received fewer bytes than declared",
            ));
        }
        let mut volume = self.volume.borrow_mut();
        let cluster = volume.cluster_bytes();
        let padding = self.declared.next_multiple_of(cluster) - self.declared;
        if padding > 0 {
            volume.write_at(self.offset + self.declared, &vec![0u8; padding as usize])?;
        }
        Ok(())
    }
}

/// Microsoft's default cluster size for a FAT32 volume of `sectors` sectors.
fn cluster_sectors(sectors: u64) -> u64 {
    match sectors {
        0..=532_480 => 1,
        532_481..=16_777_216 => 8,
        16_777_217..=33_554_432 => 16,
        33_554_433..=67_108_864 => 32,
        _ => 64,
    }
}

fn short_entry(
    name: &[u8; 11],
    attributes: u8,
    nt_flags: u8,
    first_cluster: u32,
    size: u32,
    (date, time): (u16, u16),
) -> [u8; ENTRY] {
    let mut e = [0u8; ENTRY];
    e[0..11].copy_from_slice(name);
    e[11] = attributes;
    e[12] = nt_flags;
    for at in [14, 22] {
        e[at..at + 2].copy_from_slice(&time.to_le_bytes());
    }
    for at in [16, 18, 24] {
        e[at..at + 2].copy_from_slice(&date.to_le_bytes());
    }
    e[20..22].copy_from_slice(&((first_cluster >> 16) as u16).to_le_bytes());
    e[26..28].copy_from_slice(&(first_cluster as u16).to_le_bytes());
    e[28..32].copy_from_slice(&size.to_le_bytes());
    e
}

fn valid_short_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || "$%'-_@~!(){}^#&".contains(c)
}

/// The 8.3 name of `name`: `(bytes, NT case flags, whether long name entries are needed)`.
/// A name that is already 8.3 (in one case) is stored as it is, as Windows does; any other
/// gets a generated `BASIS~N` that is unique in the directory.
fn short_name(name: &str, taken: &mut HashSet<[u8; 11]>) -> ([u8; 11], u8, bool) {
    let (base, ext) = match name.rfind('.') {
        Some(dot) if dot > 0 => (&name[..dot], &name[dot + 1..]),
        _ => (name, ""),
    };
    let one_case = |s: &str| {
        let upper = s.chars().all(|c| !c.is_ascii_lowercase());
        let lower = s.chars().all(|c| !c.is_ascii_uppercase());
        (
            upper || lower,
            lower && s.chars().any(|c| c.is_ascii_lowercase()),
        )
    };
    let (base_ok, base_lower) = one_case(base);
    let (ext_ok, ext_lower) = one_case(ext);
    let fits = !base.is_empty()
        && base.len() <= 8
        && ext.len() <= 3
        && base.chars().all(valid_short_char)
        && ext.chars().all(valid_short_char)
        && !base.contains('.');
    if fits && base_ok && ext_ok {
        let short = pad_short(base, ext);
        if taken.insert(short) {
            let flags = if base_lower { 0x08 } else { 0 } | if ext_lower { 0x10 } else { 0 };
            return (short, flags, false);
        }
    }

    let clean = |s: &str, max: usize| -> String {
        s.chars()
            .filter(|c| *c != ' ' && *c != '.')
            .map(|c| {
                if valid_short_char(c) {
                    c.to_ascii_uppercase()
                } else {
                    '_'
                }
            })
            .take(max)
            .collect()
    };
    let basis = clean(base, 6);
    let basis = if basis.is_empty() {
        "_".to_string()
    } else {
        basis
    };
    let extension = clean(ext, 3);
    for n in 1u32.. {
        let tail = format!("~{n}");
        let keep = 8 - tail.len();
        let candidate = pad_short(
            &format!("{}{}", &basis[..basis.len().min(keep)], tail),
            &extension,
        );
        if taken.insert(candidate) {
            return (candidate, 0, true);
        }
    }
    unreachable!("an unbounded counter finds a free short name")
}

fn pad_short(base: &str, ext: &str) -> [u8; 11] {
    let mut out = [b' '; 11];
    for (slot, c) in out[..8].iter_mut().zip(base.chars()) {
        *slot = c.to_ascii_uppercase() as u8;
    }
    for (slot, c) in out[8..].iter_mut().zip(ext.chars()) {
        *slot = c.to_ascii_uppercase() as u8;
    }
    out
}

/// `(date, time)` in the DOS format, UTC; the epoch of FAT is 1980.
fn dos_timestamp(now: SystemTime) -> (u16, u16) {
    let secs = now
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (days, rest) = ((secs / 86_400) as i64, secs % 86_400);
    // Civil date from days since 1970 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u16;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u16;
    let year = (yoe + era * 400 + i64::from(month <= 2)).clamp(1980, 2107) as u16;
    let date = ((year - 1980) << 9) | (month << 5) | day;
    let time = (((rest / 3600) as u16) << 11)
        | ((((rest % 3600) / 60) as u16) << 5)
        | ((rest % 60 / 2) as u16);
    (date, time)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn short(name: &str) -> (String, u8, bool) {
        let (bytes, flags, long) = short_name(name, &mut HashSet::new());
        (String::from_utf8(bytes.to_vec()).unwrap(), flags, long)
    }

    #[test]
    fn eight_dot_three_names_are_stored_as_they_are_without_long_entries() {
        assert_eq!(short("BOOTMGR"), ("BOOTMGR    ".into(), 0, false));
        assert_eq!(short("bootmgr"), ("BOOTMGR    ".into(), 0x08, false));
        assert_eq!(short("setup.exe"), ("SETUP   EXE".into(), 0x18, false));
        assert_eq!(short("BOOTX64.EFI"), ("BOOTX64 EFI".into(), 0, false));
    }

    #[test]
    fn other_names_get_a_generated_short_name_and_long_entries() {
        assert_eq!(short("boot.wim.bak"), ("BOOTWI~1BAK".into(), 0, true));
        assert_eq!(short("Sources"), ("SOURCE~1   ".into(), 0, true));
        assert_eq!(short("install2.swm"), ("INSTALL2SWM".into(), 0x18, false));
        assert_eq!(short("install10.swm"), ("INSTAL~1SWM".into(), 0, true));
        assert_eq!(short("a+b.txt"), ("A_B~1   TXT".into(), 0, true));
    }

    #[test]
    fn generated_short_names_are_unique_in_a_directory() {
        let mut taken = HashSet::new();
        let first = short_name("Windows.Boot", &mut taken).0;
        let second = short_name("Windows.Bootx", &mut taken).0;
        assert_ne!(first, second);
        assert_eq!(&second[..8], b"WINDOW~2");
    }

    #[test]
    fn dos_timestamps_encode_the_calendar() {
        let t = SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_700_000_000);
        // 2023-11-14 22:13:20 UTC
        let (date, time) = dos_timestamp(t);
        assert_eq!(
            ((date >> 9) + 1980, (date >> 5) & 15, date & 31),
            (2023, 11, 14)
        );
        assert_eq!(
            (time >> 11, (time >> 5) & 63, (time & 31) * 2),
            (22, 13, 20)
        );
    }
}
