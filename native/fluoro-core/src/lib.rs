//! Fluoro core: all Image, Drive, Flash, Verification and Customization logic.
//!
//! No FFI types live here; the C ABI is a thin layer in `fluoro-ffi`.

mod compression;
mod customization;
mod drive;
mod flash;
mod image;
mod regional;
mod scratch;
pub mod wim;
#[cfg(windows)]
mod winio;

pub use compression::{detect_file as detect_compression, Compression, ImageSource};
pub use customization::{
    validate_local_account_name, AccountNameError, AnswerFilePlacement, Customization,
    CustomizationError, MEDIA_ANSWER_PATH, SETUP_IMAGE_ANSWER_PATH,
};
#[cfg(target_os = "linux")]
pub use drive::UdisksDriveEnumerator;
pub use drive::{
    platform_drive_enumerator, Drive, DriveEnumerator, DriveError, DriveWatch, FakeDriveEnumerator,
};
#[cfg(target_os = "linux")]
pub use flash::UdisksDriveAccess;
pub use flash::{
    convert_esd_scratch_bytes, memory_pipe, plan_flash, plan_flash_tuned, plan_flash_with,
    platform_drive_access, platform_flash_runner, random_token, run_flash, run_flash_tuned,
    serve_helper, start_flash, start_flash_with_runner, AccessError, AlignedTarget, CancelToken,
    DriveAccess, DriveTarget, FileDriveAccess, Filesystem, FlashError, FlashErrorKind, FlashEvent,
    FlashHandle, FlashOptions, FlashPhase, FlashPlan, FlashRequest, FlashRunner, FlashTuning,
    HelperConnection, HelperFlashRunner, HelperLauncher, HelperLimits, HelperListener,
    HelperOutcome, InProcessHelperLauncher, InstallImageAction, InstallImagePlan, LocalFlashRunner,
    MemoryConnection, MemoryConnector, MemoryListener, PartitionPlan, PartitionScheme, PlanError,
    WriteMode, EXTRACT_OVERHEAD_BYTES, PUSH_EVERY_BYTES, SCRATCH_SLACK_BYTES,
};
#[cfg(windows)]
pub use flash::{serve_named_pipe, HelperArguments};
pub use image::{inspect_image, ImageInfo, ImageKind, InspectError, InstallImage};
pub use regional::{
    platform_regional_settings_source, FakeRegionalSettingsSource, RegionalField, RegionalSettings,
    RegionalSettingsError, RegionalSettingsReadError, RegionalSettingsSource,
};
