//! Small safe wrappers over the Windows API calls every Windows module needs.

use std::ffi::c_void;
use std::io;
use std::os::windows::io::{FromRawHandle, OwnedHandle};

use windows_sys::Win32::Foundation::{GENERIC_READ, GENERIC_WRITE, INVALID_HANDLE_VALUE};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows_sys::Win32::System::IO::DeviceIoControl;

pub(crate) const PHYSICAL_DRIVE_PREFIX: &str = r"\\.\PhysicalDrive";

/// A NUL-terminated UTF-16 copy of `text`, for the `...W` API functions.
pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub(crate) fn physical_drive_path(number: u32) -> String {
    format!("{PHYSICAL_DRIVE_PREFIX}{number}")
}

/// The disk number in `\\.\PhysicalDriveN`.
pub(crate) fn physical_drive_number(path: &str) -> Option<u32> {
    path.strip_prefix(PHYSICAL_DRIVE_PREFIX)?.parse().ok()
}

/// Opens a device or volume path. `write` asks for read and write access, otherwise the
/// handle can only be used to query (no administrator rights needed).
pub(crate) fn open_device(path: &str, write: bool) -> io::Result<OwnedHandle> {
    open_device_with(path, write, 0)
}

/// [`open_device`] with extra `FILE_FLAG_*` / attribute bits for `CreateFileW`.
pub(crate) fn open_device_with(path: &str, write: bool, flags: u32) -> io::Result<OwnedHandle> {
    let access = if write {
        GENERIC_READ | GENERIC_WRITE
    } else {
        0
    };
    let path = wide(path);
    // SAFETY: `path` is NUL terminated and outlives the call; the other arguments are plain.
    let handle = unsafe {
        CreateFileW(
            path.as_ptr(),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            std::ptr::null(),
            OPEN_EXISTING,
            flags,
            std::ptr::null_mut(),
        )
    };
    if handle == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }

    // SAFETY: `handle` is a valid handle nobody else owns.
    Ok(unsafe { OwnedHandle::from_raw_handle(handle) })
}

/// Sends a control code with an optional input; returns the number of output bytes.
pub(crate) fn ioctl(
    handle: &OwnedHandle,
    code: u32,
    input: &[u8],
    output: &mut [u8],
) -> io::Result<usize> {
    use std::os::windows::io::AsRawHandle;

    let mut returned = 0u32;
    let input_ptr: *const c_void = if input.is_empty() {
        std::ptr::null()
    } else {
        input.as_ptr().cast()
    };
    let output_ptr: *mut c_void = if output.is_empty() {
        std::ptr::null_mut()
    } else {
        output.as_mut_ptr().cast()
    };
    // SAFETY: the pointers and lengths describe the live `input` and `output` slices.
    let ok = unsafe {
        DeviceIoControl(
            handle.as_raw_handle(),
            code,
            input_ptr,
            input.len() as u32,
            output_ptr,
            output.len() as u32,
            &mut returned,
            std::ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }

    Ok(returned as usize)
}

/// The disks (`\\.\PhysicalDriveN` numbers) a volume lives on.
pub(crate) fn disks_of_volume(volume: &OwnedHandle) -> io::Result<Vec<u32>> {
    /// `CTL_CODE(IOCTL_VOLUME_BASE, 0, METHOD_BUFFERED, FILE_ANY_ACCESS)`, which the
    /// bindings do not define.
    const IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS: u32 = 0x0056_0000;

    // `NumberOfDiskExtents` (u32, padded to 8) then `DISK_EXTENT`s of 24 bytes, the first
    // field of each being the disk number.
    let mut buffer = vec![0u8; 8 + 24 * 32];
    ioctl(
        volume,
        IOCTL_VOLUME_GET_VOLUME_DISK_EXTENTS,
        &[],
        &mut buffer,
    )?;
    let count = u32::from_le_bytes(buffer[..4].try_into().unwrap()) as usize;

    Ok((0..count.min(32))
        .map(|i| {
            let at = 8 + 24 * i;
            u32::from_le_bytes(buffer[at..at + 4].try_into().unwrap())
        })
        .collect())
}
