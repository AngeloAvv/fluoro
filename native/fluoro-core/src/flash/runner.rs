//! Who performs a Flash: this process (Linux, macOS later) or an elevated helper (Windows).

use std::sync::Arc;

use super::{run_flash, CancelToken, DriveAccess, FlashEvent, FlashRequest};
use crate::drive::DriveEnumerator;

/// Performs one Flash and reports it; always ends with exactly one of `Succeeded`,
/// `Cancelled` or `Failed`, like [`run_flash`].
pub trait FlashRunner: Send + Sync {
    fn run(&self, request: &FlashRequest, cancel: &CancelToken, emit: &mut dyn FnMut(FlashEvent));
}

/// Runs the engine in this process, through the given Drive enumeration and access.
pub struct LocalFlashRunner {
    enumerator: Arc<dyn DriveEnumerator>,
    access: Arc<dyn DriveAccess>,
}

impl LocalFlashRunner {
    pub fn new(enumerator: Arc<dyn DriveEnumerator>, access: Arc<dyn DriveAccess>) -> Self {
        Self { enumerator, access }
    }
}

impl FlashRunner for LocalFlashRunner {
    fn run(&self, request: &FlashRequest, cancel: &CancelToken, emit: &mut dyn FnMut(FlashEvent)) {
        run_flash(
            request,
            self.enumerator.as_ref(),
            self.access.as_ref(),
            cancel,
            emit,
        );
    }
}

/// The runner of the OS Fluoro runs on: the engine in this process, except on Windows where
/// a one-shot helper, elevated through UAC, runs it (ADR 0002).
pub fn platform_flash_runner() -> Arc<dyn FlashRunner> {
    #[cfg(windows)]
    {
        Arc::new(super::HelperFlashRunner::new(Box::new(
            super::windows::ElevatedHelperLauncher::new(),
        )))
    }
    #[cfg(not(windows))]
    {
        Arc::new(LocalFlashRunner::new(
            Arc::from(crate::drive::platform_drive_enumerator()),
            Arc::from(super::platform_drive_access()),
        ))
    }
}
