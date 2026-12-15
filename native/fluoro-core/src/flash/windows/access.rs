//! Drive access inside the elevated helper: lock and dismount every volume of the disk, then
//! open the raw disk. Windows refuses raw writes to a disk with mounted volumes, and a
//! volume that is locked and dismounted cannot be remounted behind our back.

use std::fs::File;
use std::os::windows::io::OwnedHandle;
use std::sync::Mutex;
use std::time::Duration;

use windows_sys::Win32::Foundation::{ERROR_ACCESS_DENIED, ERROR_NO_MORE_FILES};
use windows_sys::Win32::Storage::FileSystem::{
    FindFirstVolumeW, FindNextVolumeW, FindVolumeClose, FILE_FLAG_NO_BUFFERING,
    FILE_FLAG_WRITE_THROUGH,
};
use windows_sys::Win32::System::Ioctl::{
    FSCTL_ALLOW_EXTENDED_DASD_IO, FSCTL_DISMOUNT_VOLUME, FSCTL_LOCK_VOLUME,
    IOCTL_DISK_UPDATE_PROPERTIES,
};

use crate::drive::Drive;
use crate::flash::{AccessError, AlignedTarget, DriveAccess, DriveTarget};
use crate::winio::{disks_of_volume, ioctl, open_device, open_device_with, physical_drive_number};

/// Raw disk I/O must be a multiple of the sector size; 4096 covers 512e and 4Kn disks.
const SECTOR: usize = 4096;
/// A volume in use (an antivirus scan, an indexer) often frees up within seconds.
const LOCK_ATTEMPTS: u32 = 20;
const LOCK_PAUSE: Duration = Duration::from_millis(500);

/// Locks the volumes of a disk and opens it raw. Meant for the elevated helper only.
#[derive(Default)]
pub struct WindowsDriveAccess {
    /// Volume handles held locked until the Flash ends.
    locked: Mutex<Vec<OwnedHandle>>,
}

impl WindowsDriveAccess {
    pub fn new() -> Self {
        Self::default()
    }
}

/// The volume GUID paths (`\\?\Volume{...}`, without the trailing backslash).
fn volumes() -> Result<Vec<String>, AccessError> {
    let mut buffer = [0u16; 261];
    // SAFETY: the buffer is valid for the stated length.
    let search = unsafe { FindFirstVolumeW(buffer.as_mut_ptr(), buffer.len() as u32) };
    if search == windows_sys::Win32::Foundation::INVALID_HANDLE_VALUE {
        return Err(AccessError::Unmount(format!(
            "cannot list volumes: {}",
            std::io::Error::last_os_error()
        )));
    }
    let mut found = Vec::new();
    loop {
        let length = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
        let name = String::from_utf16_lossy(&buffer[..length]);
        found.push(name.trim_end_matches('\\').to_owned());
        // SAFETY: `search` is the live handle returned above; the buffer is as before.
        let more = unsafe { FindNextVolumeW(search, buffer.as_mut_ptr(), buffer.len() as u32) };
        if more == 0 {
            let error = std::io::Error::last_os_error();
            // SAFETY: closing the search handle exactly once.
            unsafe { FindVolumeClose(search) };
            if error.raw_os_error() == Some(ERROR_NO_MORE_FILES as i32) {
                return Ok(found);
            }

            return Err(AccessError::Unmount(format!(
                "cannot list volumes: {error}"
            )));
        }
    }
}

fn lock_and_dismount(volume: &OwnedHandle, name: &str) -> Result<(), AccessError> {
    let mut last = None;
    for _ in 0..LOCK_ATTEMPTS {
        match ioctl(volume, FSCTL_LOCK_VOLUME, &[], &mut []) {
            Ok(_) => {
                return ioctl(volume, FSCTL_DISMOUNT_VOLUME, &[], &mut [])
                    .map(drop)
                    .map_err(|e| AccessError::Unmount(format!("cannot dismount {name}: {e}")))
            }
            Err(e) => last = Some(e),
        }
        std::thread::sleep(LOCK_PAUSE);
    }

    Err(AccessError::Unmount(format!(
        "{name} is in use: {}",
        last.map(|e| e.to_string()).unwrap_or_default()
    )))
}

impl DriveAccess for WindowsDriveAccess {
    fn unmount(&self, drive: &Drive) -> Result<(), AccessError> {
        let number = physical_drive_number(&drive.device_path)
            .ok_or_else(|| AccessError::Open(format!("not a physical drive: {}", drive.id)))?;
        let mut locked = self.locked.lock().unwrap();
        for name in volumes()? {
            // A volume that cannot even be queried (an optical drive, say) is not ours.
            let Ok(probe) = open_device(&name, false) else {
                continue;
            };
            if !disks_of_volume(&probe).is_ok_and(|disks| disks.contains(&number)) {
                continue;
            }
            drop(probe);
            let volume = open_device(&name, true)
                .map_err(|e| AccessError::Unmount(format!("cannot open {name}: {e}")))?;
            lock_and_dismount(&volume, &name)?;
            locked.push(volume);
        }

        Ok(())
    }

    fn open(&self, drive: &Drive) -> Result<Box<dyn DriveTarget>, AccessError> {
        // Unbuffered and written through: nothing sits in the cache manager, so the read-back
        // of a Verification comes from the hardware (story 59). `AlignedTarget` keeps every
        // transfer sector aligned in size, offset and memory, as unbuffered I/O demands.
        let flags = FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH;
        let handle = open_device_with(&drive.device_path, true, flags).map_err(|e| {
            if e.raw_os_error() == Some(ERROR_ACCESS_DENIED as i32) {
                AccessError::Denied
            } else {
                AccessError::Open(e.to_string())
            }
        })?;
        // Lets the raw disk be written past the end of its volumes. Failing is harmless.
        let _ = ioctl(&handle, FSCTL_ALLOW_EXTENDED_DASD_IO, &[], &mut []);
        let file = File::from(handle);

        Ok(Box::new(AlignedTarget::new(file, SECTOR, drive.size_bytes)))
    }

    /// Windows has no ejection worth forcing: ask it to reread the partition table, then let
    /// the volumes go so the new ones mount.
    fn eject(&self, drive: &Drive) -> Result<(), AccessError> {
        if let Ok(handle) = open_device(&drive.device_path, true) {
            let _ = ioctl(&handle, IOCTL_DISK_UPDATE_PROPERTIES, &[], &mut []);
        }
        self.locked.lock().unwrap().clear();

        Ok(())
    }
}
