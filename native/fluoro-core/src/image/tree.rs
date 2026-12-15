//! A read-only view of the files inside an Image, over ISO 9660 or UDF.

use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use super::iso9660::{self, Iso};
use super::positioned::read_some_at;
use super::udf::{self, Icb, Udf};
use super::InspectError;

/// Where an entry lives in its filesystem.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Location {
    Iso { extent: u32 },
    Udf(Icb),
}

/// A run of bytes inside the Image; `offset: None` reads as zeros.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Extent {
    pub offset: Option<u64>,
    pub len: u64,
}

/// A file or a directory inside the Image.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    pub name: String,
    pub is_dir: bool,
    pub size: u64,
    pub(super) location: Location,
}

enum Backing {
    Iso(Iso),
    Udf(Udf),
}

/// The file tree of an Image. UDF wins over ISO 9660 when both exist (as in Windows
/// installers): its names are complete and its file sizes are not capped at 4 GiB.
pub(crate) struct ImageTree {
    file: File,
    backing: Backing,
    label: Option<String>,
}

impl ImageTree {
    /// `None` when the Image holds neither a UDF nor an ISO 9660 filesystem.
    pub(crate) fn open(path: &Path) -> Result<Option<Self>, InspectError> {
        let file = File::open(path)?;
        let size = file.metadata()?.len();
        let iso = iso9660::open(&file, size)?;
        let udf = udf::open(&file, size)?;
        let (label, backing) = match (udf, iso) {
            (Some(udf), iso) => (
                iso.and_then(|i| i.label).or_else(|| udf.label.clone()),
                Backing::Udf(udf),
            ),
            (None, Some(iso)) => (iso.label.clone(), Backing::Iso(iso)),
            (None, None) => return Ok(None),
        };
        Ok(Some(Self {
            file,
            backing,
            label,
        }))
    }

    pub(crate) fn label(&self) -> Option<&str> {
        self.label.as_deref()
    }

    pub(crate) fn root(&self) -> Result<Entry, InspectError> {
        match &self.backing {
            Backing::Iso(iso) => Ok(iso.root.clone()),
            Backing::Udf(udf) => udf.root(&self.file),
        }
    }

    pub(crate) fn read_dir(&self, dir: &Entry) -> Result<Vec<Entry>, InspectError> {
        match &self.backing {
            Backing::Iso(_) => iso9660::read_dir(&self.file, dir),
            Backing::Udf(udf) => udf.read_dir(&self.file, dir),
        }
    }

    /// A child of `dir` by case-insensitive name.
    pub(crate) fn lookup(&self, dir: &Entry, name: &str) -> Result<Option<Entry>, InspectError> {
        Ok(self
            .read_dir(dir)?
            .into_iter()
            .find(|e| e.name.eq_ignore_ascii_case(name)))
    }

    /// Resolves a `/` separated path from the root, case-insensitively.
    pub(crate) fn find(&self, path: &str) -> Result<Option<Entry>, InspectError> {
        let mut current = self.root()?;
        for part in path.split('/').filter(|p| !p.is_empty()) {
            match self.lookup(&current, part)? {
                Some(next) => current = next,
                None => return Ok(None),
            }
        }
        Ok(Some(current))
    }

    /// A seekable reader over the content of a file.
    pub(crate) fn open_file(&self, entry: &Entry) -> Result<FileReader<'_>, InspectError> {
        let (extents, inline) = match &self.backing {
            Backing::Iso(_) => (iso9660::extents(entry), None),
            Backing::Udf(udf) => (
                udf.extents(&self.file, entry)?,
                udf.inline_data(&self.file, entry)?,
            ),
        };
        Ok(FileReader {
            file: &self.file,
            extents,
            inline,
            size: entry.size,
            position: 0,
        })
    }
}

pub(crate) struct FileReader<'a> {
    file: &'a File,
    extents: Vec<Extent>,
    inline: Option<Vec<u8>>,
    size: u64,
    position: u64,
}

impl Read for FileReader<'_> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.position >= self.size || buf.is_empty() {
            return Ok(0);
        }
        let want = buf.len().min((self.size - self.position) as usize);
        if let Some(inline) = &self.inline {
            let from = (self.position as usize).min(inline.len());
            let n = want.min(inline.len() - from);
            buf[..n].copy_from_slice(&inline[from..from + n]);
            self.position += n as u64;
            return Ok(n);
        }
        let mut start = 0u64;
        for extent in &self.extents {
            if self.position < start + extent.len {
                let inside = self.position - start;
                let n = want.min((extent.len - inside) as usize);
                match extent.offset {
                    Some(offset) => {
                        let n = read_some_at(self.file, &mut buf[..n], offset + inside)?;
                        if n == 0 {
                            return Err(io::ErrorKind::UnexpectedEof.into());
                        }
                        self.position += n as u64;
                        return Ok(n);
                    }
                    None => {
                        buf[..n].fill(0);
                        self.position += n as u64;
                        return Ok(n);
                    }
                }
            }
            start += extent.len;
        }
        // The descriptors cover less than the declared size.
        Err(io::ErrorKind::UnexpectedEof.into())
    }
}

impl Seek for FileReader<'_> {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        let target = match from {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(d) => self.size.checked_add_signed(d),
            SeekFrom::Current(d) => self.position.checked_add_signed(d),
        };
        match target {
            Some(n) => {
                self.position = n;
                Ok(n)
            }
            None => Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "seek before the start of the file",
            )),
        }
    }
}
