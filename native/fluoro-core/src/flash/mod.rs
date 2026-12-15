//! The Flash engine: executes a [`FlashPlan`] against a Drive access target and reports
//! phases and progress as [`FlashEvent`]s.
//!
//! Extension points: a new phase is a new [`FlashPhase`] variant emitted by [`run_flash`];
//! a new Write Mode is a new branch in [`run_flash`] next to `Raw`; a new outcome is a new
//! [`FlashEvent`] variant. Cancellation is already honoured through [`CancelToken`].

mod access;
mod aligned;
mod engine;
mod extract;
mod fat32;
mod helper;
#[cfg(target_os = "linux")]
mod linux;
mod ms_sys;
mod partition;
mod plan;
mod pushed;
mod runner;
#[cfg(windows)]
pub(crate) mod windows;

use std::fmt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

pub use access::{platform_drive_access, AccessError, DriveAccess, DriveTarget, FileDriveAccess};
pub use aligned::AlignedTarget;
pub use engine::{run_flash, run_flash_tuned};
pub use helper::{
    memory_pipe, random_token, serve_helper, HelperConnection, HelperFlashRunner, HelperLauncher,
    HelperLimits, HelperListener, HelperOutcome, InProcessHelperLauncher, MemoryConnection,
    MemoryConnector, MemoryListener,
};
#[cfg(target_os = "linux")]
pub use linux::UdisksDriveAccess;
pub use plan::{
    convert_esd_scratch_bytes, plan_flash, plan_flash_tuned, plan_flash_with, Filesystem,
    FlashOptions, FlashPlan, FlashTuning, InstallImageAction, InstallImagePlan, PartitionPlan,
    PartitionScheme, PlanError, WriteMode, EXTRACT_OVERHEAD_BYTES, SCRATCH_SLACK_BYTES,
};
pub use pushed::PUSH_EVERY_BYTES;
pub use runner::{platform_flash_runner, FlashRunner, LocalFlashRunner};
#[cfg(windows)]
pub use windows::{serve_named_pipe, HelperArguments};

use crate::customization::Customization;
use crate::drive::DriveEnumerator;

/// What a Flash goes through, in order. `Raw` runs Preparing, Writing, Verifying (when asked)
/// and Finishing; `Extract` runs Preparing, Partitioning, Formatting, Copying, Splitting (only
/// for an oversized WIM) and Finishing; before the Drive is touched it may also run Customizing
/// and Converting. More phases are added by later tickets.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashPhase {
    /// Looking the Drive up, planning, unmounting, asking the user to authorize.
    Preparing,
    /// Streaming the Image onto the Drive.
    Writing,
    /// Reading the Drive back and comparing it with the Image (only when asked for).
    Verifying,
    /// Flushing, rereading the partition table, ejecting.
    Finishing,
    /// `Extract`: writing the partition table.
    Partitioning,
    /// `Extract`: creating the filesystem.
    Formatting,
    /// `Extract`: copying the Image's files onto the filesystem.
    Copying,
    /// `Extract`: splitting the install WIM into parts that fit FAT32.
    Splitting,
    /// `Extract` with a Customization: adding the answer file to the installer's boot image.
    /// Runs before the Drive is touched.
    Customizing,
    /// `Extract` of an oversized ESD: converting it to a WIM ("Preparing Windows image"). Runs
    /// before the Drive is touched.
    Converting,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FlashErrorKind {
    /// The Drive is the system disk.
    SystemDrive,
    DriveTooSmall,
    /// No connected Drive has the requested id.
    DriveNotFound,
    ImageUnreadable,
    /// The Image is not a disk image, or its Write Mode is not implemented yet.
    Unsupported,
    /// The user dismissed the authorization prompt, or the OS refused.
    AccessDenied,
    /// The OS broker (udisks2) could not be reached.
    AccessUnavailable,
    UnmountFailed,
    /// Writing to the Drive failed.
    WriteFailed,
    /// The Drive was unplugged while the Flash ran.
    DriveRemoved,
    /// The Drive reads back differently from the Image it was just given.
    VerificationFailed,
    EjectFailed,
    /// The Customization could not be applied to the installer's boot image.
    CustomizationFailed,
    /// The disk holding the temporary files is too full to prepare the Windows image.
    NotEnoughTemporarySpace,
    /// The oversized `install.esd` could not be converted to a WIM.
    ConversionFailed,
    Internal,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashError {
    pub kind: FlashErrorKind,
    /// Technical detail for logs, never shown as is.
    pub detail: String,
}

impl FlashError {
    pub fn new(kind: FlashErrorKind, detail: impl Into<String>) -> Self {
        Self {
            kind,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for FlashError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.detail)
    }
}

impl std::error::Error for FlashError {}

/// Everything a Flash reports. Exactly one of `Succeeded`, `Cancelled` and `Failed` ends it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FlashEvent {
    PhaseStarted(FlashPhase),
    Progress {
        phase: FlashPhase,
        bytes_done: u64,
        bytes_total: u64,
        /// Time since the phase started.
        elapsed: Duration,
    },
    Succeeded,
    Cancelled,
    Failed(FlashError),
}

/// What to flash where. The Drive is named by id and looked up again by the core, so the
/// caller can never make the core believe a system disk is not one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlashRequest {
    pub image_path: PathBuf,
    pub drive_id: String,
    /// Read the Drive back and compare it with the Image after writing (Raw only).
    pub verify: bool,
    /// Windows Setup options for an `Extract` Flash; ignored by every other Write Mode.
    pub customization: Customization,
    /// The Advanced options (`Extract` only).
    pub options: FlashOptions,
}

/// Asks a running Flash to stop. Cheap to clone.
#[derive(Debug, Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

/// A Flash running on its own thread.
pub struct FlashHandle {
    cancel: CancelToken,
    thread: Option<JoinHandle<()>>,
}

impl FlashHandle {
    pub fn cancel_token(&self) -> CancelToken {
        self.cancel.clone()
    }

    /// Waits for the Flash to end.
    pub fn join(mut self) {
        self.wait();
    }

    fn wait(&mut self) {
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for FlashHandle {
    /// Dropping a Flash that still runs cancels it, then waits for it to stop.
    fn drop(&mut self) {
        self.cancel.cancel();
        self.wait();
    }
}

/// Runs a Flash on a new thread, calling `on_event` from it.
pub fn start_flash(
    request: FlashRequest,
    enumerator: Arc<dyn DriveEnumerator>,
    access: Arc<dyn DriveAccess>,
    on_event: Box<dyn FnMut(FlashEvent) + Send>,
) -> FlashHandle {
    start_flash_with_runner(
        request,
        Arc::new(LocalFlashRunner::new(enumerator, access)),
        on_event,
    )
}

/// Like [`start_flash`], with the Flash performed by `runner`.
pub fn start_flash_with_runner(
    request: FlashRequest,
    runner: Arc<dyn FlashRunner>,
    on_event: Box<dyn FnMut(FlashEvent) + Send>,
) -> FlashHandle {
    let cancel = CancelToken::new();
    let token = cancel.clone();
    let mut on_event = on_event;
    let thread = std::thread::spawn(move || {
        runner.run(&request, &token, &mut *on_event);
    });

    FlashHandle {
        cancel,
        thread: Some(thread),
    }
}
