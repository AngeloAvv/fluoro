//! Drive access: "a writable block target". The Flash engine only sees these traits.
//!
//! Two families implement them: OS-brokered real Drives (udisks2 on Linux; `authopen` later;
//! raw disk handles inside the elevated helper on Windows) and [`FileDriveAccess`], a file standing in for a Drive in tests.

use std::fmt;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, Write};
use std::sync::{Arc, Mutex};

use crate::drive::Drive;

/// An open, writable Drive. Everything a Flash writes goes through one of these.
pub trait DriveTarget: Read + Write + Seek + Send {
    /// Pushes everything written so far to the hardware.
    fn sync(&mut self) -> io::Result<()>;

    /// Forgets whatever the OS keeps in memory about this Drive, so that the next read comes
    /// from the hardware. Call it after [`sync`](Self::sync): only clean data can be dropped.
    /// Verification relies on it, or it would compare the Image with its own copy in the
    /// page cache (story 59).
    fn discard_cache(&mut self) -> io::Result<()>;
}

impl DriveTarget for File {
    fn sync(&mut self) -> io::Result<()> {
        self.sync_data()
    }

    #[cfg(unix)]
    fn discard_cache(&mut self) -> io::Result<()> {
        use std::os::fd::AsRawFd;

        self.sync_data()?;
        // SAFETY: plain call on a descriptor `self` keeps open; length 0 means "to the end".
        // For a block device the advice drops the clean pages of the device's page cache.
        let code =
            unsafe { libc::posix_fadvise(self.as_raw_fd(), 0, 0, libc::POSIX_FADV_DONTNEED) };
        match code {
            0 => Ok(()),
            code => Err(io::Error::from_raw_os_error(code)),
        }
    }

    /// Windows opens the raw disk unbuffered (`FILE_FLAG_NO_BUFFERING`): nothing is cached.
    #[cfg(not(unix))]
    fn discard_cache(&mut self) -> io::Result<()> {
        self.sync_data()
    }
}

#[derive(Debug)]
pub enum AccessError {
    /// Drive access is not implemented for this OS.
    Unsupported,
    /// The OS broker (or the user at its prompt) refused to give access.
    Denied,
    /// The OS service could not be reached or answered unexpectedly.
    Unavailable(String),
    /// A partition of the Drive could not be unmounted (it is probably in use).
    Unmount(String),
    /// The Drive could not be opened for writing.
    Open(String),
    /// The Drive could not be ejected after the Flash.
    Eject(String),
}

impl fmt::Display for AccessError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AccessError::Unsupported => write!(f, "Drive access is not supported here"),
            AccessError::Denied => write!(f, "access to the Drive was denied"),
            AccessError::Unavailable(why) => write!(f, "Drive access unavailable: {why}"),
            AccessError::Unmount(why) => write!(f, "cannot unmount the Drive: {why}"),
            AccessError::Open(why) => write!(f, "cannot open the Drive: {why}"),
            AccessError::Eject(why) => write!(f, "cannot eject the Drive: {why}"),
        }
    }
}

impl std::error::Error for AccessError {}

/// Gets a [`Drive`] ready, hands out a writable descriptor of it, and lets go of it.
pub trait DriveAccess: Send + Sync {
    /// Unmounts every mounted partition of the Drive. Does nothing when none is mounted.
    fn unmount(&self, drive: &Drive) -> Result<(), AccessError>;

    /// Opens the whole Drive for writing. This is where the OS asks the user to authorize.
    fn open(&self, drive: &Drive) -> Result<Box<dyn DriveTarget>, AccessError>;

    /// After a successful Flash: asks the OS to reread the partition table, then ejects.
    fn eject(&self, drive: &Drive) -> Result<(), AccessError>;
}

/// A [`DriveAccess`] backed by plain files: the Drive's `device_path` is a file the test
/// created (an empty image file), so the engine runs the same code as in production.
#[derive(Clone, Default)]
pub struct FileDriveAccess {
    calls: Arc<Mutex<Vec<String>>>,
    corrupt_at: Option<u64>,
    /// The Drive also answers reads from a "page cache" until the cache is discarded.
    page_cache: bool,
}

impl FileDriveAccess {
    pub fn new() -> Self {
        Self::default()
    }

    /// A faulty Drive: the byte written at `offset` is stored with its low bit flipped.
    pub fn corrupting_byte_at(offset: u64) -> Self {
        Self {
            corrupt_at: Some(offset),
            ..Self::default()
        }
    }

    /// A faulty Drive behind a page cache: like [`corrupting_byte_at`](Self::corrupting_byte_at),
    /// but reads return what was written (not what was stored) until the engine discards the
    /// cache, as the kernel does for a freshly written device.
    pub fn corrupting_byte_behind_a_page_cache(offset: u64) -> Self {
        Self {
            corrupt_at: Some(offset),
            page_cache: true,
            ..Self::default()
        }
    }

    /// What the engine asked for, in order: `unmount`, `open`, `eject`.
    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().unwrap().clone()
    }

    fn record(&self, call: &str) {
        self.calls.lock().unwrap().push(call.to_owned());
    }
}

impl DriveAccess for FileDriveAccess {
    fn unmount(&self, _: &Drive) -> Result<(), AccessError> {
        self.record("unmount");
        Ok(())
    }

    fn open(&self, drive: &Drive) -> Result<Box<dyn DriveTarget>, AccessError> {
        self.record("open");
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&drive.device_path)
            .map_err(|e| AccessError::Open(e.to_string()))?;

        Ok(match self.corrupt_at {
            Some(offset) => Box::new(CorruptingTarget {
                file,
                offset,
                cache: self.page_cache.then(Vec::new),
            }),
            None => Box::new(file),
        })
    }

    fn eject(&self, _: &Drive) -> Result<(), AccessError> {
        self.record("eject");
        Ok(())
    }
}

/// A [`File`] that stores one byte wrong, like a failing flash chip.
struct CorruptingTarget {
    file: File,
    offset: u64,
    /// What was written, as the page cache holds it; `None` once discarded (or never cached).
    cache: Option<Vec<u8>>,
}

impl Read for CorruptingTarget {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let Some(cache) = &self.cache else {
            return self.file.read(buf);
        };
        let start = self.file.stream_position()?;
        let from = (start as usize).min(cache.len());
        let count = buf.len().min(cache.len() - from);
        buf[..count].copy_from_slice(&cache[from..from + count]);
        self.file.seek(io::SeekFrom::Start(start + count as u64))?;

        Ok(count)
    }
}

impl Seek for CorruptingTarget {
    fn seek(&mut self, pos: io::SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

impl Write for CorruptingTarget {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let start = self.file.stream_position()?;
        let end = start + buf.len() as u64;
        if let Some(cache) = &mut self.cache {
            cache.resize(cache.len().max(end as usize), 0);
            cache[start as usize..end as usize].copy_from_slice(buf);
        }
        if (start..end).contains(&self.offset) {
            let mut copy = buf.to_vec();
            copy[(self.offset - start) as usize] ^= 1;
            return self.file.write(&copy);
        }
        self.file.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl DriveTarget for CorruptingTarget {
    fn sync(&mut self) -> io::Result<()> {
        self.file.sync_data()
    }

    fn discard_cache(&mut self) -> io::Result<()> {
        self.cache = None;
        self.file.discard_cache()
    }
}

/// The Drive access of the OS Fluoro runs on.
pub fn platform_drive_access() -> Box<dyn DriveAccess> {
    #[cfg(target_os = "linux")]
    {
        Box::new(super::linux::UdisksDriveAccess::new())
    }
    #[cfg(windows)]
    {
        Box::new(super::windows::WindowsDriveAccess::new())
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        Box::new(UnsupportedAccess)
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
struct UnsupportedAccess;

#[cfg(not(any(target_os = "linux", windows)))]
impl DriveAccess for UnsupportedAccess {
    fn unmount(&self, _: &Drive) -> Result<(), AccessError> {
        Err(AccessError::Unsupported)
    }

    fn open(&self, _: &Drive) -> Result<Box<dyn DriveTarget>, AccessError> {
        Err(AccessError::Unsupported)
    }

    fn eject(&self, _: &Drive) -> Result<(), AccessError> {
        Err(AccessError::Unsupported)
    }
}
