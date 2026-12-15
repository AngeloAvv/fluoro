//! Fluoro C ABI over `fluoro-core`.
//!
//! Conventions (see the foundation notes):
//! - every function returns an `i32` status (`FLUORO_STATUS_*`), `0` meaning success;
//! - strings are UTF-8, NUL-terminated; strings handed out by Rust are owned by Rust and
//!   released with the matching `*_free` function;
//! - structs are plain `#[repr(C)]` and filled by the caller-provided out pointer;
//! - nothing unwinds across the boundary: panics become `FLUORO_STATUS_INTERNAL`.
//!
//! `include/fluoro.h` is generated from this file by cbindgen (see `build.rs`).

#![allow(clippy::missing_safety_doc)]

use std::ffi::{c_char, c_void, CStr, CString};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::Path;
use std::ptr;

use std::sync::Arc;

use fluoro_core::{
    inspect_image, platform_drive_enumerator, platform_flash_runner,
    platform_regional_settings_source, start_flash_with_runner, Compression, Customization, Drive,
    DriveEnumerator, DriveError, DriveWatch, FlashErrorKind, FlashEvent, FlashHandle, FlashOptions,
    FlashPhase, FlashRequest, FlashRunner, ImageKind, InspectError, PartitionScheme,
    RegionalSettings, RegionalSettingsReadError, RegionalSettingsSource,
};

pub const FLUORO_STATUS_OK: i32 = 0;
pub const FLUORO_STATUS_INVALID_ARGUMENT: i32 = 1;
pub const FLUORO_STATUS_UNREADABLE: i32 = 2;
pub const FLUORO_STATUS_NOT_AN_IMAGE: i32 = 3;
pub const FLUORO_STATUS_INTERNAL: i32 = 4;
/// Drive enumeration is not implemented on this OS.
pub const FLUORO_STATUS_UNSUPPORTED: i32 = 5;
/// The OS service that lists Drives (udisks2 on Linux) could not be reached.
pub const FLUORO_STATUS_DRIVES_UNAVAILABLE: i32 = 6;
/// Windows would not tell the regional settings of the current user.
pub const FLUORO_STATUS_REGIONAL_SETTINGS_UNAVAILABLE: i32 = 7;

pub const FLUORO_IMAGE_KIND_UNKNOWN: i32 = 0;
pub const FLUORO_IMAGE_KIND_HYBRID_LINUX: i32 = 1;
pub const FLUORO_IMAGE_KIND_WINDOWS_INSTALLER: i32 = 2;

pub const FLUORO_COMPRESSION_NONE: i32 = 0;
pub const FLUORO_COMPRESSION_XZ: i32 = 1;
pub const FLUORO_COMPRESSION_GZIP: i32 = 2;
pub const FLUORO_COMPRESSION_ZSTD: i32 = 3;
pub const FLUORO_COMPRESSION_BZIP2: i32 = 4;

/// Result of inspecting an Image. Free with `fluoro_image_info_free`.
#[repr(C)]
pub struct FluoroImageInfo {
    /// One of `FLUORO_IMAGE_KIND_*`.
    pub kind: i32,
    /// Uncompressed size; for a compressed Image that does not record it, the file's size.
    pub size_bytes: u64,
    /// One of `FLUORO_COMPRESSION_*`; compressed Images are only ever flashed Raw.
    pub compression: i32,
    /// False when `size_bytes` is only a lower bound (compressed, size not recorded).
    pub size_is_exact: bool,
    /// Volume label, or NULL when the Image has none.
    pub volume_label: *mut c_char,
    /// Path of the install image (WIM/ESD) inside a Windows installer, otherwise NULL.
    pub install_image_path: *mut c_char,
    pub install_image_size_bytes: u64,
}

impl Default for FluoroImageInfo {
    fn default() -> Self {
        Self {
            kind: FLUORO_IMAGE_KIND_UNKNOWN,
            size_bytes: 0,
            compression: FLUORO_COMPRESSION_NONE,
            size_is_exact: true,
            volume_label: ptr::null_mut(),
            install_image_path: ptr::null_mut(),
            install_image_size_bytes: 0,
        }
    }
}

/// Version of this C ABI; bumped on every incompatible change.
#[no_mangle]
pub extern "C" fn fluoro_abi_version() -> u32 {
    1
}

/// Inspects the Image at the UTF-8 `path` and fills `out`.
///
/// On success the caller must release `out` with `fluoro_image_info_free`.
#[no_mangle]
pub unsafe extern "C" fn fluoro_inspect_image(
    path: *const c_char,
    out: *mut FluoroImageInfo,
) -> i32 {
    if path.is_null() || out.is_null() {
        return FLUORO_STATUS_INVALID_ARGUMENT;
    }
    let result = catch_unwind(AssertUnwindSafe(|| {
        let Ok(path) = CStr::from_ptr(path).to_str() else {
            return FLUORO_STATUS_INVALID_ARGUMENT;
        };
        match inspect_image(Path::new(path)) {
            Ok(info) => {
                let (install_path, install_size) = match &info.install_image {
                    Some(i) => (to_c(&i.path), i.size_bytes),
                    None => (ptr::null_mut(), 0),
                };
                *out = FluoroImageInfo {
                    kind: match info.kind {
                        ImageKind::Unknown => FLUORO_IMAGE_KIND_UNKNOWN,
                        ImageKind::HybridLinux => FLUORO_IMAGE_KIND_HYBRID_LINUX,
                        ImageKind::WindowsInstaller => FLUORO_IMAGE_KIND_WINDOWS_INSTALLER,
                    },
                    size_bytes: info.size_bytes,
                    compression: match info.compression {
                        None => FLUORO_COMPRESSION_NONE,
                        Some(Compression::Xz) => FLUORO_COMPRESSION_XZ,
                        Some(Compression::Gzip) => FLUORO_COMPRESSION_GZIP,
                        Some(Compression::Zstd) => FLUORO_COMPRESSION_ZSTD,
                        Some(Compression::Bzip2) => FLUORO_COMPRESSION_BZIP2,
                    },
                    size_is_exact: info.size_is_exact,
                    volume_label: info.volume_label.as_deref().map_or(ptr::null_mut(), to_c),
                    install_image_path: install_path,
                    install_image_size_bytes: install_size,
                };
                FLUORO_STATUS_OK
            }
            Err(InspectError::Unreadable(_)) => FLUORO_STATUS_UNREADABLE,
            Err(InspectError::NotAnImage) => FLUORO_STATUS_NOT_AN_IMAGE,
        }
    }));
    result.unwrap_or(FLUORO_STATUS_INTERNAL)
}

/// The regional settings of the current Windows user. Free with `fluoro_regional_settings_free`.
#[repr(C)]
pub struct FluoroRegionalSettings {
    /// Locale name, such as `it-IT`.
    pub language: *mut c_char,
    /// Keyboard as `<language id>:<layout id>`, such as `0410:00000410`.
    pub input_locale: *mut c_char,
    /// Windows time zone id, such as `W. Europe Standard Time`.
    pub time_zone: *mut c_char,
}

/// Reads the regional settings of the user running the app into `out`.
///
/// Returns `FLUORO_STATUS_UNSUPPORTED` when the host is not Windows and
/// `FLUORO_STATUS_REGIONAL_SETTINGS_UNAVAILABLE` when Windows would not tell. On success the
/// caller must release `out` with `fluoro_regional_settings_free`.
#[no_mangle]
pub unsafe extern "C" fn fluoro_current_regional_settings(out: *mut FluoroRegionalSettings) -> i32 {
    if out.is_null() {
        return FLUORO_STATUS_INVALID_ARGUMENT;
    }
    catch_unwind(AssertUnwindSafe(|| {
        read_regional_settings(platform_regional_settings_source().as_ref(), &mut *out)
    }))
    .unwrap_or(FLUORO_STATUS_INTERNAL)
}

fn read_regional_settings(
    source: &dyn RegionalSettingsSource,
    out: &mut FluoroRegionalSettings,
) -> i32 {
    match source.current() {
        Ok(settings) => {
            *out = FluoroRegionalSettings {
                language: to_c(&settings.language),
                input_locale: to_c(&settings.input_locale),
                time_zone: to_c(&settings.time_zone),
            };
            FLUORO_STATUS_OK
        }
        Err(RegionalSettingsReadError::Unsupported) => FLUORO_STATUS_UNSUPPORTED,
        Err(RegionalSettingsReadError::Failed(_)) => FLUORO_STATUS_REGIONAL_SETTINGS_UNAVAILABLE,
    }
}

/// Releases the strings of a `FluoroRegionalSettings` filled by
/// `fluoro_current_regional_settings`.
#[no_mangle]
pub unsafe extern "C" fn fluoro_regional_settings_free(settings: *mut FluoroRegionalSettings) {
    if settings.is_null() {
        return;
    }
    let settings = &mut *settings;
    for s in [
        &mut settings.language,
        &mut settings.input_locale,
        &mut settings.time_zone,
    ] {
        if !s.is_null() {
            drop(CString::from_raw(*s));
            *s = ptr::null_mut();
        }
    }
}

/// Releases the strings of a `FluoroImageInfo` filled by `fluoro_inspect_image`.
#[no_mangle]
pub unsafe extern "C" fn fluoro_image_info_free(info: *mut FluoroImageInfo) {
    if info.is_null() {
        return;
    }
    let info = &mut *info;
    for s in [&mut info.volume_label, &mut info.install_image_path] {
        if !s.is_null() {
            drop(CString::from_raw(*s));
            *s = ptr::null_mut();
        }
    }
}

fn to_c(s: &str) -> *mut c_char {
    CString::new(s.replace('\0', "")).map_or(ptr::null_mut(), CString::into_raw)
}

/// One Drive. Owned by the `FluoroDriveList` that holds it.
#[repr(C)]
pub struct FluoroDrive {
    pub id: *mut c_char,
    pub name: *mut c_char,
    pub size_bytes: u64,
    /// Path of the whole-disk block device, such as `/dev/sdb`.
    pub device_path: *mut c_char,
    pub removable: bool,
    pub usb: bool,
    /// The OS runs from this Drive: it can never be flashed.
    pub system: bool,
}

/// The connected Drives. Free with `fluoro_drive_list_free`.
#[repr(C)]
pub struct FluoroDriveList {
    pub items: *mut FluoroDrive,
    pub len: usize,
}

impl Default for FluoroDriveList {
    fn default() -> Self {
        Self {
            items: ptr::null_mut(),
            len: 0,
        }
    }
}

/// Called from a Rust thread when the Drives may have changed; list them again.
pub type FluoroDrivesChangedCallback = extern "C" fn(user_data: *mut c_void);

/// Handle of a running Drive change notification. Stop with `fluoro_drives_watch_stop`.
pub struct FluoroDrivesWatch {
    _watch: DriveWatch,
}

fn status_of(error: &DriveError) -> i32 {
    match error {
        DriveError::Unsupported => FLUORO_STATUS_UNSUPPORTED,
        DriveError::Unavailable(_) => FLUORO_STATUS_DRIVES_UNAVAILABLE,
    }
}

fn drive_list_from(drives: Vec<Drive>) -> FluoroDriveList {
    let items: Box<[FluoroDrive]> = drives
        .iter()
        .map(|d| FluoroDrive {
            id: to_c(&d.id),
            name: to_c(&d.name),
            size_bytes: d.size_bytes,
            device_path: to_c(&d.device_path),
            removable: d.removable,
            usb: d.usb,
            system: d.system,
        })
        .collect();
    let len = items.len();

    FluoroDriveList {
        items: Box::into_raw(items) as *mut FluoroDrive,
        len,
    }
}

fn list_drives_with(enumerator: &dyn DriveEnumerator, out: &mut FluoroDriveList) -> i32 {
    match enumerator.list() {
        Ok(drives) => {
            *out = drive_list_from(drives);
            FLUORO_STATUS_OK
        }
        Err(error) => status_of(&error),
    }
}

struct SendPtr(*mut c_void);
// The pointer is opaque to Rust and only handed back to the caller's callback.
unsafe impl Send for SendPtr {}
unsafe impl Sync for SendPtr {}

fn watch_drives_with(
    enumerator: &dyn DriveEnumerator,
    callback: FluoroDrivesChangedCallback,
    user_data: *mut c_void,
    out: &mut *mut FluoroDrivesWatch,
) -> i32 {
    let user_data = SendPtr(user_data);
    let on_change = Box::new(move || {
        let user_data = &user_data;
        callback(user_data.0);
    });

    match enumerator.watch(on_change) {
        Ok(watch) => {
            *out = Box::into_raw(Box::new(FluoroDrivesWatch { _watch: watch }));
            FLUORO_STATUS_OK
        }
        Err(error) => status_of(&error),
    }
}

/// Lists the connected Drives (internal disks and the system disk included) into `out`.
///
/// On success the caller must release `out` with `fluoro_drive_list_free`.
#[no_mangle]
pub unsafe extern "C" fn fluoro_list_drives(out: *mut FluoroDriveList) -> i32 {
    if out.is_null() {
        return FLUORO_STATUS_INVALID_ARGUMENT;
    }
    catch_unwind(AssertUnwindSafe(|| {
        list_drives_with(platform_drive_enumerator().as_ref(), &mut *out)
    }))
    .unwrap_or(FLUORO_STATUS_INTERNAL)
}

/// Releases a list filled by `fluoro_list_drives`.
#[no_mangle]
pub unsafe extern "C" fn fluoro_drive_list_free(list: *mut FluoroDriveList) {
    if list.is_null() || (*list).items.is_null() {
        return;
    }
    let list = &mut *list;
    let items = Box::from_raw(ptr::slice_from_raw_parts_mut(list.items, list.len));
    for drive in items.iter() {
        for s in [drive.id, drive.name, drive.device_path] {
            if !s.is_null() {
                drop(CString::from_raw(s));
            }
        }
    }
    list.items = ptr::null_mut();
    list.len = 0;
}

/// Starts calling `callback(user_data)` from a Rust thread whenever the Drives may have
/// changed. On success `out` receives a handle to release with `fluoro_drives_watch_stop`.
#[no_mangle]
pub unsafe extern "C" fn fluoro_drives_watch(
    callback: FluoroDrivesChangedCallback,
    user_data: *mut c_void,
    out: *mut *mut FluoroDrivesWatch,
) -> i32 {
    if out.is_null() {
        return FLUORO_STATUS_INVALID_ARGUMENT;
    }
    catch_unwind(AssertUnwindSafe(|| {
        watch_drives_with(
            platform_drive_enumerator().as_ref(),
            callback,
            user_data,
            &mut *out,
        )
    }))
    .unwrap_or(FLUORO_STATUS_INTERNAL)
}

/// Stops a watch started by `fluoro_drives_watch`. No callback runs after it returns, bar
/// one that is already in flight.
#[no_mangle]
pub unsafe extern "C" fn fluoro_drives_watch_stop(watch: *mut FluoroDrivesWatch) {
    if !watch.is_null() {
        drop(Box::from_raw(watch));
    }
}

pub const FLUORO_FLASH_EVENT_PHASE_STARTED: i32 = 0;
pub const FLUORO_FLASH_EVENT_PROGRESS: i32 = 1;
pub const FLUORO_FLASH_EVENT_SUCCEEDED: i32 = 2;
pub const FLUORO_FLASH_EVENT_CANCELLED: i32 = 3;
pub const FLUORO_FLASH_EVENT_FAILED: i32 = 4;

pub const FLUORO_FLASH_PHASE_PREPARING: i32 = 0;
pub const FLUORO_FLASH_PHASE_WRITING: i32 = 1;
pub const FLUORO_FLASH_PHASE_FINISHING: i32 = 2;
pub const FLUORO_FLASH_PHASE_VERIFYING: i32 = 3;
pub const FLUORO_FLASH_PHASE_PARTITIONING: i32 = 4;
pub const FLUORO_FLASH_PHASE_FORMATTING: i32 = 5;
pub const FLUORO_FLASH_PHASE_COPYING: i32 = 6;
pub const FLUORO_FLASH_PHASE_SPLITTING: i32 = 7;
pub const FLUORO_FLASH_PHASE_CUSTOMIZING: i32 = 8;
pub const FLUORO_FLASH_PHASE_CONVERTING: i32 = 9;

/// No error: the `error` argument of every event but `FAILED`.
pub const FLUORO_FLASH_ERROR_NONE: i32 = 0;
pub const FLUORO_FLASH_ERROR_SYSTEM_DRIVE: i32 = 1;
pub const FLUORO_FLASH_ERROR_DRIVE_TOO_SMALL: i32 = 2;
pub const FLUORO_FLASH_ERROR_DRIVE_NOT_FOUND: i32 = 3;
pub const FLUORO_FLASH_ERROR_IMAGE_UNREADABLE: i32 = 4;
pub const FLUORO_FLASH_ERROR_UNSUPPORTED: i32 = 5;
pub const FLUORO_FLASH_ERROR_ACCESS_DENIED: i32 = 6;
pub const FLUORO_FLASH_ERROR_ACCESS_UNAVAILABLE: i32 = 7;
pub const FLUORO_FLASH_ERROR_UNMOUNT_FAILED: i32 = 8;
pub const FLUORO_FLASH_ERROR_WRITE_FAILED: i32 = 9;
pub const FLUORO_FLASH_ERROR_EJECT_FAILED: i32 = 10;
pub const FLUORO_FLASH_ERROR_INTERNAL: i32 = 11;
pub const FLUORO_FLASH_ERROR_VERIFICATION_FAILED: i32 = 12;
pub const FLUORO_FLASH_ERROR_DRIVE_REMOVED: i32 = 13;
pub const FLUORO_FLASH_ERROR_CUSTOMIZATION_FAILED: i32 = 14;
pub const FLUORO_FLASH_ERROR_NOT_ENOUGH_TEMPORARY_SPACE: i32 = 15;
pub const FLUORO_FLASH_ERROR_CONVERSION_FAILED: i32 = 16;

/// `FluoroFlashRequest.customization`: Setup no longer stops on the TPM 2.0, Secure Boot and
/// RAM requirements.
pub const FLUORO_CUSTOMIZATION_REMOVE_REQUIREMENTS: i32 = 1;
/// `FluoroFlashRequest.customization`: Setup no longer insists on an online Microsoft account.
pub const FLUORO_CUSTOMIZATION_REMOVE_ONLINE_ACCOUNT: i32 = 2;
/// `FluoroFlashRequest.customization`: Windows no longer asks the privacy and data collection
/// questions on first start.
pub const FLUORO_CUSTOMIZATION_SKIP_PRIVACY_QUESTIONS: i32 = 4;
/// `FluoroFlashRequest.customization`: Windows no longer turns on BitLocker device encryption.
pub const FLUORO_CUSTOMIZATION_DISABLE_BITLOCKER: i32 = 8;

pub const FLUORO_PARTITION_SCHEME_MBR: i32 = 0;
pub const FLUORO_PARTITION_SCHEME_GPT: i32 = 1;

/// What to flash where. The Drive is named by its id; the core looks it up again itself.
#[repr(C)]
pub struct FluoroFlashRequest {
    pub image_path: *const c_char,
    pub drive_id: *const c_char,
    /// Non-zero: read the Drive back and compare it with the Image after writing.
    pub verify: i32,
    /// Bit set of `FLUORO_CUSTOMIZATION_*`, 0 for a stock installer. Only an `Extract` Flash
    /// of a Windows installer uses it; any other Flash ignores it.
    pub customization: i32,
    /// UTF-8 name of a local account to create (no password), or null for none. Only an
    /// `Extract` Flash of a Windows installer uses it; a name Windows refuses fails the Flash
    /// with `FLUORO_FLASH_ERROR_CUSTOMIZATION_FAILED` before the Drive is touched.
    pub local_account_name: *const c_char,
    /// UTF-8 regional settings of the current Windows user, as `fluoro_current_regional_settings`
    /// returned them, applied to the new installation: all three non-null, or all three null for
    /// none. Only an `Extract` Flash of a Windows installer uses them; values Windows refuses
    /// fail the Flash with `FLUORO_FLASH_ERROR_CUSTOMIZATION_FAILED` before the Drive is touched.
    pub regional_language: *const c_char,
    pub regional_input_locale: *const c_char,
    pub regional_time_zone: *const c_char,
    /// `FLUORO_PARTITION_SCHEME_*`, for an `Extract` Flash.
    pub partition_scheme: i32,
    /// UTF-8 volume label for an `Extract` Flash, or null to keep the Image's own.
    pub volume_label: *const c_char,
}

/// Called from a Rust thread for every Flash event. All arguments are plain values, so the
/// call can be posted to another thread (`NativeCallable.listener`):
/// - `event`: one of `FLUORO_FLASH_EVENT_*`;
/// - `phase`: `FLUORO_FLASH_PHASE_*`, meaningful for `PHASE_STARTED` and `PROGRESS`;
/// - `bytes_done`, `bytes_total`, `elapsed_ms` (since the phase started): `PROGRESS` only;
/// - `error`: `FLUORO_FLASH_ERROR_*`, meaningful for `FAILED`.
///
/// Exactly one of `SUCCEEDED`, `CANCELLED` and `FAILED` ends a Flash.
pub type FluoroFlashEventCallback = extern "C" fn(
    user_data: *mut c_void,
    event: i32,
    phase: i32,
    bytes_done: u64,
    bytes_total: u64,
    elapsed_ms: u64,
    error: i32,
);

/// Handle of a Flash. Release with `fluoro_flash_free`.
pub struct FluoroFlash {
    handle: FlashHandle,
}

fn phase_code(phase: FlashPhase) -> i32 {
    match phase {
        FlashPhase::Preparing => FLUORO_FLASH_PHASE_PREPARING,
        FlashPhase::Writing => FLUORO_FLASH_PHASE_WRITING,
        FlashPhase::Verifying => FLUORO_FLASH_PHASE_VERIFYING,
        FlashPhase::Finishing => FLUORO_FLASH_PHASE_FINISHING,
        FlashPhase::Partitioning => FLUORO_FLASH_PHASE_PARTITIONING,
        FlashPhase::Formatting => FLUORO_FLASH_PHASE_FORMATTING,
        FlashPhase::Copying => FLUORO_FLASH_PHASE_COPYING,
        FlashPhase::Splitting => FLUORO_FLASH_PHASE_SPLITTING,
        FlashPhase::Customizing => FLUORO_FLASH_PHASE_CUSTOMIZING,
        FlashPhase::Converting => FLUORO_FLASH_PHASE_CONVERTING,
    }
}

fn error_code(kind: FlashErrorKind) -> i32 {
    match kind {
        FlashErrorKind::SystemDrive => FLUORO_FLASH_ERROR_SYSTEM_DRIVE,
        FlashErrorKind::DriveTooSmall => FLUORO_FLASH_ERROR_DRIVE_TOO_SMALL,
        FlashErrorKind::DriveNotFound => FLUORO_FLASH_ERROR_DRIVE_NOT_FOUND,
        FlashErrorKind::ImageUnreadable => FLUORO_FLASH_ERROR_IMAGE_UNREADABLE,
        FlashErrorKind::Unsupported => FLUORO_FLASH_ERROR_UNSUPPORTED,
        FlashErrorKind::AccessDenied => FLUORO_FLASH_ERROR_ACCESS_DENIED,
        FlashErrorKind::AccessUnavailable => FLUORO_FLASH_ERROR_ACCESS_UNAVAILABLE,
        FlashErrorKind::UnmountFailed => FLUORO_FLASH_ERROR_UNMOUNT_FAILED,
        FlashErrorKind::WriteFailed => FLUORO_FLASH_ERROR_WRITE_FAILED,
        FlashErrorKind::VerificationFailed => FLUORO_FLASH_ERROR_VERIFICATION_FAILED,
        FlashErrorKind::EjectFailed => FLUORO_FLASH_ERROR_EJECT_FAILED,
        FlashErrorKind::DriveRemoved => FLUORO_FLASH_ERROR_DRIVE_REMOVED,
        FlashErrorKind::CustomizationFailed => FLUORO_FLASH_ERROR_CUSTOMIZATION_FAILED,
        FlashErrorKind::NotEnoughTemporarySpace => FLUORO_FLASH_ERROR_NOT_ENOUGH_TEMPORARY_SPACE,
        FlashErrorKind::ConversionFailed => FLUORO_FLASH_ERROR_CONVERSION_FAILED,
        FlashErrorKind::Internal => FLUORO_FLASH_ERROR_INTERNAL,
    }
}

fn start_flash_with(
    runner: Arc<dyn FlashRunner>,
    request: FlashRequest,
    callback: FluoroFlashEventCallback,
    user_data: *mut c_void,
    out: &mut *mut FluoroFlash,
) -> i32 {
    let user_data = SendPtr(user_data);
    let on_event = Box::new(move |event: FlashEvent| {
        let user_data = &user_data;
        let none = FLUORO_FLASH_ERROR_NONE;
        let (kind, phase, done, total, elapsed, error) = match event {
            FlashEvent::PhaseStarted(phase) => (
                FLUORO_FLASH_EVENT_PHASE_STARTED,
                phase_code(phase),
                0,
                0,
                0,
                none,
            ),
            FlashEvent::Progress {
                phase,
                bytes_done,
                bytes_total,
                elapsed,
            } => (
                FLUORO_FLASH_EVENT_PROGRESS,
                phase_code(phase),
                bytes_done,
                bytes_total,
                elapsed.as_millis() as u64,
                none,
            ),
            FlashEvent::Succeeded => (FLUORO_FLASH_EVENT_SUCCEEDED, 0, 0, 0, 0, none),
            FlashEvent::Cancelled => (FLUORO_FLASH_EVENT_CANCELLED, 0, 0, 0, 0, none),
            FlashEvent::Failed(e) => (FLUORO_FLASH_EVENT_FAILED, 0, 0, 0, 0, error_code(e.kind)),
        };
        callback(user_data.0, kind, phase, done, total, elapsed, error);
    });
    let handle = start_flash_with_runner(request, runner, on_event);
    *out = Box::into_raw(Box::new(FluoroFlash { handle }));

    FLUORO_STATUS_OK
}

/// Starts a Flash on a Rust thread and returns at once; `callback` receives its events.
///
/// On success `out` receives a handle to release with `fluoro_flash_free`, which must not
/// happen before the ending event arrived (it waits for the thread).
#[no_mangle]
pub unsafe extern "C" fn fluoro_flash_start(
    request: *const FluoroFlashRequest,
    callback: FluoroFlashEventCallback,
    user_data: *mut c_void,
    out: *mut *mut FluoroFlash,
) -> i32 {
    if request.is_null() || out.is_null() {
        return FLUORO_STATUS_INVALID_ARGUMENT;
    }
    let request = &*request;
    if request.image_path.is_null() || request.drive_id.is_null() {
        return FLUORO_STATUS_INVALID_ARGUMENT;
    }
    catch_unwind(AssertUnwindSafe(|| {
        let (Ok(image_path), Ok(drive_id)) = (
            CStr::from_ptr(request.image_path).to_str(),
            CStr::from_ptr(request.drive_id).to_str(),
        ) else {
            return FLUORO_STATUS_INVALID_ARGUMENT;
        };
        let Some(mut customization) = u8::try_from(request.customization)
            .ok()
            .and_then(Customization::from_bits)
        else {
            return FLUORO_STATUS_INVALID_ARGUMENT;
        };
        if !request.local_account_name.is_null() {
            let Ok(name) = CStr::from_ptr(request.local_account_name).to_str() else {
                return FLUORO_STATUS_INVALID_ARGUMENT;
            };
            customization.local_account_name = Some(name.to_owned());
        }
        let regional = [
            request.regional_language,
            request.regional_input_locale,
            request.regional_time_zone,
        ];
        if regional.iter().any(|p| p.is_null()) {
            if regional.iter().any(|p| !p.is_null()) {
                return FLUORO_STATUS_INVALID_ARGUMENT;
            }
        } else {
            let [Ok(language), Ok(input_locale), Ok(time_zone)] =
                regional.map(|p| CStr::from_ptr(p).to_str())
            else {
                return FLUORO_STATUS_INVALID_ARGUMENT;
            };
            customization.regional_settings = Some(RegionalSettings {
                language: language.to_owned(),
                input_locale: input_locale.to_owned(),
                time_zone: time_zone.to_owned(),
            });
        }
        let partition_scheme = match request.partition_scheme {
            FLUORO_PARTITION_SCHEME_MBR => PartitionScheme::Mbr,
            FLUORO_PARTITION_SCHEME_GPT => PartitionScheme::Gpt,
            _ => return FLUORO_STATUS_INVALID_ARGUMENT,
        };
        let volume_label = if request.volume_label.is_null() {
            None
        } else {
            match CStr::from_ptr(request.volume_label).to_str() {
                Ok(label) => Some(label.to_owned()),
                Err(_) => return FLUORO_STATUS_INVALID_ARGUMENT,
            }
        };
        start_flash_with(
            platform_flash_runner(),
            FlashRequest {
                image_path: image_path.into(),
                drive_id: drive_id.to_owned(),
                verify: request.verify != 0,
                customization,
                options: FlashOptions {
                    partition_scheme,
                    volume_label,
                },
            },
            callback,
            user_data,
            &mut *out,
        )
    }))
    .unwrap_or(FLUORO_STATUS_INTERNAL)
}

/// Asks the Flash to stop at the next opportunity. It then ends with `CANCELLED`.
#[no_mangle]
pub unsafe extern "C" fn fluoro_flash_cancel(flash: *mut FluoroFlash) {
    if !flash.is_null() {
        (*flash).handle.cancel_token().cancel();
    }
}

/// Releases a Flash handle. A Flash that still runs is cancelled and waited for.
#[no_mangle]
pub unsafe extern "C" fn fluoro_flash_free(flash: *mut FluoroFlash) {
    if !flash.is_null() {
        drop(Box::from_raw(flash));
    }
}

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[cfg(test)]
mod flash_tests {
    use super::common;
    use super::*;
    use fluoro_core::{FakeDriveEnumerator, FileDriveAccess, LocalFlashRunner};
    use std::sync::Mutex;

    /// `(event, phase, bytes_done, bytes_total, error)` of every callback.
    type Seen = (i32, i32, u64, u64, i32);
    static EVENTS: Mutex<Vec<Seen>> = Mutex::new(Vec::new());

    extern "C" fn collect(
        _: *mut c_void,
        event: i32,
        phase: i32,
        done: u64,
        total: u64,
        _elapsed: u64,
        error: i32,
    ) {
        EVENTS
            .lock()
            .unwrap()
            .push((event, phase, done, total, error));
    }

    fn run(system: bool) -> Vec<Seen> {
        EVENTS.lock().unwrap().clear();
        let dir = std::env::temp_dir().join(format!("fluoro-ffi-flash-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bytes = common::linux_hybrid_iso();
        let image = common::write_fixture(&dir, "a.iso", &bytes);
        let device = dir.join("drive.img");
        std::fs::write(&device, b"").unwrap();
        let drive = Drive {
            id: "k".into(),
            name: "k".into(),
            size_bytes: 1 << 30,
            device_path: device.to_string_lossy().into_owned(),
            removable: true,
            usb: true,
            system,
        };
        let mut out = ptr::null_mut();

        let status = start_flash_with(
            Arc::new(LocalFlashRunner::new(
                Arc::new(FakeDriveEnumerator::new(vec![drive])),
                Arc::new(FileDriveAccess::new()),
            )),
            FlashRequest {
                image_path: image,
                drive_id: "k".into(),
                verify: false,
                customization: Customization::default(),
                options: Default::default(),
            },
            collect,
            ptr::null_mut(),
            &mut out,
        );
        assert_eq!(status, FLUORO_STATUS_OK);
        // Freeing cancels a Flash that still runs: wait for its ending event first.
        while !EVENTS
            .lock()
            .unwrap()
            .last()
            .is_some_and(|e| e.0 >= FLUORO_FLASH_EVENT_SUCCEEDED)
        {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        unsafe { fluoro_flash_free(out) };

        EVENTS.lock().unwrap().clone()
    }

    // One test: the callback sink is a process-wide static.
    #[test]
    fn events_arrive_as_scalars_and_the_system_disk_is_refused() {
        let ok = run(false);
        assert_eq!(ok.first().unwrap().0, FLUORO_FLASH_EVENT_PHASE_STARTED);
        assert_eq!(
            ok.last().unwrap(),
            &(FLUORO_FLASH_EVENT_SUCCEEDED, 0, 0, 0, 0)
        );
        let progress = ok
            .iter()
            .rfind(|e| e.0 == FLUORO_FLASH_EVENT_PROGRESS)
            .unwrap();
        assert_eq!(progress.1, FLUORO_FLASH_PHASE_WRITING);
        assert_eq!(progress.2, progress.3);

        let refused = run(true);
        assert_eq!(
            refused.last().unwrap(),
            &(
                FLUORO_FLASH_EVENT_FAILED,
                0,
                0,
                0,
                FLUORO_FLASH_ERROR_SYSTEM_DRIVE
            )
        );
    }
}

#[cfg(test)]
mod phase_tests {
    use super::*;

    #[test]
    fn every_phase_has_its_stable_wire_code() {
        let table = [
            (FlashPhase::Preparing, 0),
            (FlashPhase::Writing, 1),
            (FlashPhase::Finishing, 2),
            (FlashPhase::Verifying, 3),
            (FlashPhase::Partitioning, 4),
            (FlashPhase::Formatting, 5),
            (FlashPhase::Copying, 6),
            (FlashPhase::Splitting, 7),
            (FlashPhase::Customizing, 8),
            (FlashPhase::Converting, 9),
        ];
        for (phase, code) in table {
            assert_eq!(phase_code(phase), code, "{phase:?}");
        }
    }

    #[test]
    fn every_error_has_its_own_stable_code() {
        let table = [
            (FlashErrorKind::CustomizationFailed, 14),
            (FlashErrorKind::NotEnoughTemporarySpace, 15),
            (FlashErrorKind::ConversionFailed, 16),
        ];
        for (kind, code) in table {
            assert_eq!(error_code(kind), code, "{kind:?}");
        }
    }
}

#[cfg(test)]
mod customization_tests {
    use super::*;
    use std::ffi::CString;

    extern "C" fn ignore(_: *mut c_void, _: i32, _: i32, _: u64, _: u64, _: u64, _: i32) {}

    fn start_with(customization: i32) -> i32 {
        start_with_account(customization, ptr::null())
    }

    fn start_with_account(customization: i32, local_account_name: *const c_char) -> i32 {
        start_with_all(customization, local_account_name, [ptr::null(); 3])
    }

    fn start_with_all(
        customization: i32,
        local_account_name: *const c_char,
        regional: [*const c_char; 3],
    ) -> i32 {
        let image = CString::new("/nonexistent.iso").unwrap();
        let drive = CString::new("none").unwrap();
        let request = FluoroFlashRequest {
            image_path: image.as_ptr(),
            drive_id: drive.as_ptr(),
            verify: 0,
            customization,
            local_account_name,
            regional_language: regional[0],
            regional_input_locale: regional[1],
            regional_time_zone: regional[2],
            partition_scheme: FLUORO_PARTITION_SCHEME_MBR,
            volume_label: ptr::null(),
        };
        let mut out = ptr::null_mut();

        unsafe { fluoro_flash_start(&request, ignore, ptr::null_mut(), &mut out) }
    }

    fn start_with_regional(regional: [*const c_char; 3]) -> i32 {
        start_with_all(0, ptr::null(), regional)
    }

    #[test]
    fn unknown_customization_bits_are_refused_before_anything_starts() {
        assert_eq!(start_with(16), FLUORO_STATUS_INVALID_ARGUMENT);
        assert_eq!(start_with(-1), FLUORO_STATUS_INVALID_ARGUMENT);
    }

    #[test]
    fn the_customization_constants_match_the_core_bit_set() {
        assert_eq!(
            Customization::from_bits(FLUORO_CUSTOMIZATION_REMOVE_REQUIREMENTS as u8),
            Some(Customization {
                remove_requirements: true,
                ..Default::default()
            })
        );
        assert_eq!(
            Customization::from_bits(FLUORO_CUSTOMIZATION_REMOVE_ONLINE_ACCOUNT as u8),
            Some(Customization {
                remove_online_account: true,
                ..Default::default()
            })
        );
        assert_eq!(
            Customization::from_bits(FLUORO_CUSTOMIZATION_SKIP_PRIVACY_QUESTIONS as u8),
            Some(Customization {
                skip_privacy_questions: true,
                ..Default::default()
            })
        );
        assert_eq!(
            Customization::from_bits(FLUORO_CUSTOMIZATION_DISABLE_BITLOCKER as u8),
            Some(Customization {
                disable_bitlocker: true,
                ..Default::default()
            })
        );
    }

    #[test]
    fn regional_settings_come_all_three_or_not_at_all() {
        let value = CString::new("x").unwrap();
        let some = value.as_ptr();

        assert_eq!(
            start_with_regional([some, ptr::null(), ptr::null()]),
            FLUORO_STATUS_INVALID_ARGUMENT
        );
        assert_eq!(
            start_with_regional([some, some, ptr::null()]),
            FLUORO_STATUS_INVALID_ARGUMENT
        );
        let bad = CString::new(vec![0xff, 0xfe]).unwrap();
        assert_eq!(
            start_with_regional([some, some, bad.as_ptr()]),
            FLUORO_STATUS_INVALID_ARGUMENT
        );
    }

    #[test]
    fn a_local_account_name_that_is_not_utf8_is_refused() {
        let bad = CString::new(vec![0xff, 0xfe]).unwrap();

        assert_eq!(
            start_with_account(0, bad.as_ptr()),
            FLUORO_STATUS_INVALID_ARGUMENT
        );
    }
}

#[cfg(test)]
mod regional_tests {
    use super::*;
    use fluoro_core::FakeRegionalSettingsSource;

    fn read(source: FakeRegionalSettingsSource) -> (i32, FluoroRegionalSettings) {
        let mut out = FluoroRegionalSettings {
            language: ptr::null_mut(),
            input_locale: ptr::null_mut(),
            time_zone: ptr::null_mut(),
        };
        let status = read_regional_settings(&source, &mut out);

        (status, out)
    }

    #[test]
    fn the_values_cross_the_boundary_and_are_freed() {
        let (status, mut out) = read(FakeRegionalSettingsSource(Ok(RegionalSettings {
            language: "it-IT".into(),
            input_locale: "0410:00000410".into(),
            time_zone: "W. Europe Standard Time".into(),
        })));

        assert_eq!(status, FLUORO_STATUS_OK);
        let text = |p: *mut c_char| unsafe { CStr::from_ptr(p) }.to_str().unwrap().to_owned();
        assert_eq!(text(out.language), "it-IT");
        assert_eq!(text(out.input_locale), "0410:00000410");
        assert_eq!(text(out.time_zone), "W. Europe Standard Time");
        unsafe { fluoro_regional_settings_free(&mut out) };
        assert!(out.language.is_null() && out.input_locale.is_null() && out.time_zone.is_null());
    }

    #[test]
    fn a_host_without_a_windows_user_and_a_failed_read_have_their_own_statuses() {
        let (unsupported, _) = read(FakeRegionalSettingsSource(Err(
            RegionalSettingsReadError::Unsupported,
        )));
        let (failed, out) = read(FakeRegionalSettingsSource(Err(
            RegionalSettingsReadError::Failed("no".into()),
        )));

        assert_eq!(unsupported, FLUORO_STATUS_UNSUPPORTED);
        assert_eq!(failed, FLUORO_STATUS_REGIONAL_SETTINGS_UNAVAILABLE);
        assert!(out.language.is_null());
    }

    #[cfg(not(windows))]
    #[test]
    fn this_host_is_not_windows() {
        let mut out = FluoroRegionalSettings {
            language: ptr::null_mut(),
            input_locale: ptr::null_mut(),
            time_zone: ptr::null_mut(),
        };

        assert_eq!(
            unsafe { fluoro_current_regional_settings(&mut out) },
            FLUORO_STATUS_UNSUPPORTED
        );
    }
}

#[cfg(test)]
mod drive_tests {
    use super::*;
    use fluoro_core::FakeDriveEnumerator;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn stick() -> Drive {
        Drive {
            id: "k".into(),
            name: "Kingston".into(),
            size_bytes: 16_000_000_000,
            device_path: "/dev/sdb".into(),
            removable: true,
            usb: true,
            system: false,
        }
    }

    #[test]
    fn the_list_carries_every_field_and_frees_cleanly() {
        let fake = FakeDriveEnumerator::new(vec![stick()]);
        let mut list = FluoroDriveList::default();

        assert_eq!(list_drives_with(&fake, &mut list), FLUORO_STATUS_OK);

        assert_eq!(list.len, 1);
        let drive = unsafe { &*list.items };
        assert_eq!(
            unsafe { CStr::from_ptr(drive.name) }.to_str().unwrap(),
            "Kingston"
        );
        assert_eq!(
            unsafe { CStr::from_ptr(drive.device_path) }
                .to_str()
                .unwrap(),
            "/dev/sdb"
        );
        assert_eq!(drive.size_bytes, 16_000_000_000);
        assert!(drive.removable && drive.usb && !drive.system);
        unsafe { fluoro_drive_list_free(&mut list) };
        assert!(list.items.is_null());
    }

    static CHANGES: AtomicUsize = AtomicUsize::new(0);

    extern "C" fn count(_: *mut c_void) {
        CHANGES.fetch_add(1, Ordering::SeqCst);
    }

    #[test]
    fn the_callback_fires_on_hotplug_until_the_watch_is_stopped() {
        let fake = FakeDriveEnumerator::new(vec![]);
        let mut watch = ptr::null_mut();
        assert_eq!(
            watch_drives_with(&fake, count, ptr::null_mut(), &mut watch),
            FLUORO_STATUS_OK
        );

        fake.set(vec![stick()]);
        assert_eq!(CHANGES.load(Ordering::SeqCst), 1);

        unsafe { fluoro_drives_watch_stop(watch) };
        fake.set(vec![]);
        assert_eq!(CHANGES.load(Ordering::SeqCst), 1);
    }
}
