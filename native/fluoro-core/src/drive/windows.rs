//! Drive enumeration on Windows: whole physical disks (`\\.\PhysicalDriveN`), queried with
//! handles opened without any access right, so no elevation is needed to list them.

use std::time::Duration;

use windows_sys::Win32::System::Ioctl::{
    IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_STORAGE_QUERY_PROPERTY,
};
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;

use super::polling::watch_by_polling;
use super::{Drive, DriveEnumerator, DriveError, DriveWatch};
use crate::winio::{disks_of_volume, ioctl, open_device, physical_drive_path};

/// Windows numbers disks from 0 without a documented upper bound; this is far more than
/// anyone plugs in.
const MAX_DISKS: u32 = 64;

/// `STORAGE_BUS_TYPE` values that make a disk an external one.
const BUS_USB: i32 = 7;
const BUS_SD: i32 = 12;
const BUS_MMC: i32 = 13;

/// How often the Drive list is compared to report plugs and unplugs.
const POLL_EVERY: Duration = Duration::from_secs(2);

/// Lists Drives through the Windows storage IOCTLs.
#[derive(Clone, Copy, Default)]
pub struct WindowsDriveEnumerator;

impl WindowsDriveEnumerator {
    pub fn new() -> Self {
        Self
    }
}

impl DriveEnumerator for WindowsDriveEnumerator {
    fn list(&self) -> Result<Vec<Drive>, DriveError> {
        list_drives()
    }

    fn watch(&self, on_change: Box<dyn Fn() + Send + Sync>) -> Result<DriveWatch, DriveError> {
        Ok(watch_by_polling(POLL_EVERY, list_drives, on_change))
    }
}

fn unavailable(error: impl std::fmt::Display) -> DriveError {
    DriveError::Unavailable(error.to_string())
}

fn list_drives() -> Result<Vec<Drive>, DriveError> {
    // Failing to know the system disk fails the whole listing: a Drive list that cannot say
    // which disk Windows runs from must not be offered for flashing.
    let system = system_disks().map_err(|e| unavailable(format!("system disk: {e}")))?;
    let mut drives = Vec::new();
    for number in 0..MAX_DISKS {
        let path = physical_drive_path(number);
        // Missing numbers are normal (disks come and go), and so are disks that refuse a
        // query, such as an empty card reader: they are not Drives.
        let Ok(handle) = open_device(&path, false) else {
            continue;
        };
        let Some(properties) = StorageProperties::query(&handle) else {
            continue;
        };
        let Some(size) = disk_size(&handle).filter(|size| *size > 0) else {
            continue;
        };
        drives.push(Drive {
            id: format!("PhysicalDrive{number}"),
            name: properties.name.unwrap_or_else(|| format!("Disk {number}")),
            size_bytes: size,
            device_path: path,
            removable: properties.removable || matches!(properties.bus, BUS_USB | BUS_SD | BUS_MMC),
            usb: properties.bus == BUS_USB,
            system: system.contains(&number),
        });
    }

    Ok(drives)
}

struct StorageProperties {
    name: Option<String>,
    removable: bool,
    bus: i32,
}

impl StorageProperties {
    /// Reads a `STORAGE_DEVICE_DESCRIPTOR`: removable flag at byte 10, vendor and product
    /// string offsets at 12 and 16, bus type at 28.
    fn query(handle: &std::os::windows::io::OwnedHandle) -> Option<Self> {
        // STORAGE_PROPERTY_QUERY: StorageDeviceProperty (0), PropertyStandardQuery (0).
        let query = [0u8; 12];
        let mut out = vec![0u8; 1024];
        let len = ioctl(handle, IOCTL_STORAGE_QUERY_PROPERTY, &query, &mut out).ok()?;
        if len < 32 {
            return None;
        }
        let u32_at = |at: usize| u32::from_le_bytes(out[at..at + 4].try_into().unwrap());
        let text_at = |offset: u32| -> Option<String> {
            let start = offset as usize;
            if start == 0 || start >= len {
                return None;
            }
            let end = out[start..len].iter().position(|b| *b == 0)? + start;
            let text = String::from_utf8_lossy(&out[start..end]).trim().to_owned();

            (!text.is_empty()).then_some(text)
        };
        let name = [text_at(u32_at(12)), text_at(u32_at(16))]
            .into_iter()
            .flatten()
            .collect::<Vec<_>>()
            .join(" ");

        Some(Self {
            name: (!name.is_empty()).then_some(name),
            removable: out[10] != 0,
            bus: u32_at(28) as i32,
        })
    }
}

/// `DISK_GEOMETRY_EX.DiskSize` (byte 24): the capacity, readable without any access right.
fn disk_size(handle: &std::os::windows::io::OwnedHandle) -> Option<u64> {
    let mut out = vec![0u8; 256];
    let len = ioctl(handle, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[], &mut out).ok()?;
    if len < 32 {
        return None;
    }

    u64::try_from(i64::from_le_bytes(out[24..32].try_into().unwrap())).ok()
}

/// The disks holding the volume Windows is installed on.
pub(crate) fn system_disks() -> std::io::Result<Vec<u32>> {
    let mut buffer = [0u16; 260];
    // SAFETY: the buffer is valid for the stated number of UTF-16 units.
    let written = unsafe { GetSystemDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if written < 2 || written > buffer.len() {
        return Err(std::io::Error::last_os_error());
    }
    let directory = String::from_utf16_lossy(&buffer[..written]);
    // `C:\Windows\system32` -> `\\.\C:`
    let volume = format!(r"\\.\{}", &directory[..2]);

    disks_of_volume(&open_device(&volume, false)?)
}
