//! Image inspection: reads UDF and ISO 9660 structures directly from the file, without mounting.

use std::fmt;
use std::fs::File;
use std::io::{self, Read};
use std::path::Path;

mod iso9660;
mod positioned;
mod tree;
mod udf;

pub(crate) use tree::{Entry, ImageTree};

use self::positioned::read_exact_at;
use crate::compression::{self, Compression, ImageSource};

/// What Fluoro recognises an Image to be.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageKind {
    WindowsInstaller,
    HybridLinux,
    Unknown,
}

/// The install image (WIM or ESD) of a Windows installer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallImage {
    /// Path inside the Image, lowercase, `/` separated (e.g. `sources/install.wim`).
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImageInfo {
    pub kind: ImageKind,
    /// The Image's size once decompressed; when a compressed Image does not record it, the
    /// size of the file on disk (a lower bound).
    pub size_bytes: u64,
    /// Set when the Image is compressed. Compressed Images are only ever flashed `Raw`.
    pub compression: Option<Compression>,
    /// `false` when `size_bytes` is only a lower bound (compressed, size not recorded).
    pub size_is_exact: bool,
    pub volume_label: Option<String>,
    pub install_image: Option<InstallImage>,
}

#[derive(Debug)]
pub enum InspectError {
    /// The file could not be opened or read.
    Unreadable(io::Error),
    /// The file is readable but is not a disk image Fluoro understands.
    NotAnImage,
}

impl fmt::Display for InspectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InspectError::Unreadable(e) => write!(f, "cannot read the Image: {e}"),
            InspectError::NotAnImage => write!(f, "the file is not a disk image"),
        }
    }
}

impl std::error::Error for InspectError {}

impl From<io::Error> for InspectError {
    fn from(e: io::Error) -> Self {
        match e.kind() {
            io::ErrorKind::UnexpectedEof => InspectError::NotAnImage,
            _ => InspectError::Unreadable(e),
        }
    }
}

/// Inspects the Image at `path` and determines its Image Kind.
pub fn inspect_image(path: &Path) -> Result<ImageInfo, InspectError> {
    let file = File::open(path)?;
    let size_bytes = file.metadata()?.len();
    if let Some(format) = compression::detect_file(path)? {
        return inspect_compressed(path, format, size_bytes);
    }
    let hybrid = is_hybrid(&file, size_bytes)?;

    let Some(tree) = ImageTree::open(path)? else {
        return if hybrid {
            Ok(ImageInfo {
                kind: ImageKind::Unknown,
                size_bytes,
                compression: None,
                size_is_exact: true,
                volume_label: None,
                install_image: None,
            })
        } else {
            Err(InspectError::NotAnImage)
        };
    };

    let install_image = find_install_image(&tree)?;
    let kind = if install_image.is_some() && has_windows_boot_files(&tree)? {
        ImageKind::WindowsInstaller
    } else if hybrid {
        ImageKind::HybridLinux
    } else {
        ImageKind::Unknown
    };

    Ok(ImageInfo {
        kind,
        size_bytes,
        compression: None,
        size_is_exact: true,
        volume_label: tree.label().map(str::to_string),
        install_image: install_image.filter(|_| kind == ImageKind::WindowsInstaller),
    })
}

/// A compressed Image is read just far enough to tell whether it carries a partition table;
/// whatever it is, it is copied `Raw`.
fn inspect_compressed(
    path: &Path,
    format: Compression,
    file_size: u64,
) -> Result<ImageInfo, InspectError> {
    let mut source = ImageSource::open(path)?;
    let mut head = [0u8; 1024];
    let mut filled = 0;
    while filled < head.len() {
        match source.read(&mut head[filled..]) {
            Ok(0) => break,
            Ok(n) => filled += n,
            // A corrupt stream is an unreadable Image, not "something else".
            Err(e) => return Err(InspectError::Unreadable(e)),
        }
    }
    if filled == 0 {
        return Err(InspectError::NotAnImage);
    }
    let known = compression::uncompressed_size(path, format)?;
    let kind = if looks_hybrid(&head[..filled]) {
        ImageKind::HybridLinux
    } else {
        ImageKind::Unknown
    };

    Ok(ImageInfo {
        kind,
        size_bytes: known.unwrap_or(file_size),
        compression: Some(format),
        size_is_exact: known.is_some(),
        volume_label: None,
        install_image: None,
    })
}

fn is_hybrid(file: &File, size_bytes: u64) -> Result<bool, InspectError> {
    if size_bytes < 1024 {
        return Ok(false);
    }
    let mut head = [0u8; 1024];
    read_exact_at(file, &mut head, 0)?;
    Ok(looks_hybrid(&head))
}

fn looks_hybrid(head: &[u8]) -> bool {
    if head.len() < 512 {
        return false;
    }
    let mbr_signature = head[510] == 0x55 && head[511] == 0xAA;
    let has_partition = (0..4).any(|i| head[446 + i * 16 + 4] != 0);
    let gpt = head.get(512..520) == Some(b"EFI PART");
    (mbr_signature && has_partition) || gpt
}

fn find_install_image(tree: &ImageTree) -> Result<Option<InstallImage>, InspectError> {
    let Some(sources) = tree.find("sources")? else {
        return Ok(None);
    };
    if !sources.is_dir {
        return Ok(None);
    }
    for name in ["install.wim", "install.esd", "install.swm"] {
        if let Some(f) = tree.lookup(&sources, name)? {
            if !f.is_dir {
                return Ok(Some(InstallImage {
                    path: format!("sources/{name}"),
                    size_bytes: f.size,
                }));
            }
        }
    }
    Ok(None)
}

fn has_windows_boot_files(tree: &ImageTree) -> Result<bool, InspectError> {
    let root = tree.root()?;
    Ok(tree.lookup(&root, "bootmgr")?.is_some() || tree.lookup(&root, "efi")?.is_some())
}
