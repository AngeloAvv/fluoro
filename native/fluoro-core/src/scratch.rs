//! Temporary files of a Flash: a scratch directory that removes itself, and how much room the
//! disk holding it has left.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// A temporary directory removed on drop.
pub(crate) struct ScratchDir(PathBuf);

impl ScratchDir {
    /// A new directory under `root`, or under the system's temporary directory when `None`.
    pub(crate) fn new_in(root: Option<&Path>, tag: &str) -> io::Result<Self> {
        use std::sync::atomic::{AtomicU64, Ordering};
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let base = root.map_or_else(std::env::temp_dir, Path::to_path_buf);
        let path = base.join(format!(
            "fluoro-{tag}-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path)?;

        Ok(Self(path))
    }

    pub(crate) fn new(tag: &str) -> io::Result<Self> {
        Self::new_in(None, tag)
    }

    pub(crate) fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The directory scratch files go to when none is given.
pub(crate) fn default_root() -> PathBuf {
    std::env::temp_dir()
}

/// Bytes a new file can still use in the filesystem holding `dir`.
pub(crate) fn free_bytes(dir: &Path) -> io::Result<u64> {
    imp::free_bytes(dir)
}

#[cfg(unix)]
mod imp {
    use std::ffi::CString;
    use std::io;
    use std::os::unix::ffi::OsStrExt;
    use std::path::Path;

    pub(super) fn free_bytes(dir: &Path) -> io::Result<u64> {
        let path = CString::new(dir.as_os_str().as_bytes())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "NUL in path"))?;
        // SAFETY: `path` is NUL-terminated and `stats` is a valid out struct.
        let mut stats: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(path.as_ptr(), &mut stats) } != 0 {
            return Err(io::Error::last_os_error());
        }
        // `f_bavail` counts the blocks an unprivileged process can use, in `f_frsize` units.
        let block = if stats.f_frsize > 0 {
            stats.f_frsize
        } else {
            stats.f_bsize
        };

        Ok((stats.f_bavail as u64).saturating_mul(block as u64))
    }
}

#[cfg(windows)]
mod imp {
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;

    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

    pub(super) fn free_bytes(dir: &Path) -> io::Result<u64> {
        let wide: Vec<u16> = dir.as_os_str().encode_wide().chain(Some(0)).collect();
        let mut available = 0u64;
        // SAFETY: `wide` is NUL-terminated; the other out pointers may be null.
        let ok = unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut available,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(available)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scratch_dir_is_removed_on_drop() {
        let root = ScratchDir::new("scratch-test").unwrap();
        let inner = ScratchDir::new_in(Some(root.path()), "inner").unwrap();
        let path = inner.path().to_path_buf();
        fs::write(path.join("file"), b"x").unwrap();
        assert!(path.starts_with(root.path()));
        drop(inner);
        assert!(!path.exists());
    }

    #[test]
    fn free_bytes_of_the_temp_dir_is_not_zero() {
        assert!(free_bytes(&default_root()).unwrap() > 0);
    }
}
