//! Drive enumeration: which Drives are connected, and when that changes.
//!
//! The OS-specific part sits behind [`DriveEnumerator`]; everything above it (the FFI layer,
//! the Flash engine) only sees the trait, so a [`FakeDriveEnumerator`] stands in for real
//! hardware in tests.

mod fake;
#[cfg(target_os = "linux")]
mod linux;
mod polling;
#[cfg(windows)]
mod windows;

use std::fmt;

pub use fake::FakeDriveEnumerator;
#[cfg(target_os = "linux")]
pub use linux::UdisksDriveEnumerator;
#[cfg(windows)]
pub use windows::WindowsDriveEnumerator;

/// A storage device an Image can be flashed onto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Drive {
    /// Stable identifier of the Drive while it stays plugged in.
    pub id: String,
    /// Human readable name, usually vendor and model.
    pub name: String,
    pub size_bytes: u64,
    /// Path of the whole-disk block device, such as `/dev/sdb`.
    pub device_path: String,
    pub removable: bool,
    pub usb: bool,
    /// Whether the OS runs from this Drive. The system disk can never be flashed.
    pub system: bool,
}

#[derive(Debug)]
pub enum DriveError {
    /// Drive enumeration is not implemented for this OS.
    Unsupported,
    /// The OS service that lists Drives could not be reached or answered unexpectedly.
    Unavailable(String),
}

impl fmt::Display for DriveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DriveError::Unsupported => write!(f, "drive enumeration is not supported here"),
            DriveError::Unavailable(why) => write!(f, "drive enumeration unavailable: {why}"),
        }
    }
}

impl std::error::Error for DriveError {}

/// Keeps a change notification alive; dropping it stops the notifications.
pub struct DriveWatch {
    _guard: Box<dyn Send>,
}

impl DriveWatch {
    pub fn new(guard: impl Send + 'static) -> Self {
        Self {
            _guard: Box::new(guard),
        }
    }
}

/// Lists Drives and reports when the list may have changed.
pub trait DriveEnumerator: Send + Sync {
    /// The Drives connected right now, including internal disks and the system disk.
    fn list(&self) -> Result<Vec<Drive>, DriveError>;

    /// Calls `on_change` (from another thread) whenever a Drive is plugged in, removed or
    /// otherwise altered, until the returned [`DriveWatch`] is dropped. The callback carries
    /// no data: call [`DriveEnumerator::list`] again.
    fn watch(&self, on_change: Box<dyn Fn() + Send + Sync>) -> Result<DriveWatch, DriveError>;
}

/// The enumerator of the OS Fluoro runs on.
pub fn platform_drive_enumerator() -> Box<dyn DriveEnumerator> {
    #[cfg(target_os = "linux")]
    {
        Box::new(UdisksDriveEnumerator::new())
    }
    #[cfg(windows)]
    {
        Box::new(WindowsDriveEnumerator::new())
    }
    #[cfg(not(any(target_os = "linux", windows)))]
    {
        Box::new(Unsupported)
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
struct Unsupported;

#[cfg(not(any(target_os = "linux", windows)))]
impl DriveEnumerator for Unsupported {
    fn list(&self) -> Result<Vec<Drive>, DriveError> {
        Err(DriveError::Unsupported)
    }

    fn watch(&self, _: Box<dyn Fn() + Send + Sync>) -> Result<DriveWatch, DriveError> {
        Err(DriveError::Unsupported)
    }
}
