//! The engine proper: one synchronous Flash, reporting through a callback.

use std::io::{self, Read, SeekFrom, Write};
use std::time::{Duration, Instant};

use super::extract::Extract;
use super::pushed::{PushedProgress, PushingTarget};
use super::{
    plan_flash_with, AccessError, CancelToken, DriveAccess, DriveTarget, FlashError,
    FlashErrorKind, FlashEvent, FlashPhase, FlashRequest, FlashTuning, PlanError, WriteMode,
};
use crate::compression::ImageSource;
use crate::drive::DriveEnumerator;
use crate::image::{inspect_image, InspectError};

const CHUNK: usize = 4 * 1024 * 1024;
const PROGRESS_EVERY: Duration = Duration::from_millis(100);

/// Runs a whole Flash and emits its events; always ends with exactly one of `Succeeded`,
/// `Cancelled` or `Failed`.
pub fn run_flash(
    request: &FlashRequest,
    enumerator: &dyn DriveEnumerator,
    access: &dyn DriveAccess,
    cancel: &CancelToken,
    emit: &mut dyn FnMut(FlashEvent),
) {
    run_flash_tuned(
        request,
        enumerator,
        access,
        cancel,
        &FlashTuning::default(),
        emit,
    );
}

/// [`run_flash`] with other FAT32 limits (tests use small ones to split small fixtures).
pub fn run_flash_tuned(
    request: &FlashRequest,
    enumerator: &dyn DriveEnumerator,
    access: &dyn DriveAccess,
    cancel: &CancelToken,
    tuning: &FlashTuning,
    emit: &mut dyn FnMut(FlashEvent),
) {
    let outcome = flash(request, enumerator, access, cancel, tuning, emit);
    emit(match outcome {
        Ok(Outcome::Done) => FlashEvent::Succeeded,
        Ok(Outcome::Cancelled) => FlashEvent::Cancelled,
        Err(error) => FlashEvent::Failed(error),
    });
}

pub(super) enum Outcome {
    Done,
    Cancelled,
}

fn flash(
    request: &FlashRequest,
    enumerator: &dyn DriveEnumerator,
    access: &dyn DriveAccess,
    cancel: &CancelToken,
    tuning: &FlashTuning,
    emit: &mut dyn FnMut(FlashEvent),
) -> Result<Outcome, FlashError> {
    emit(FlashEvent::PhaseStarted(FlashPhase::Preparing));
    let drive = enumerator
        .list()
        .map_err(|e| FlashError::new(FlashErrorKind::DriveNotFound, e.to_string()))?
        .into_iter()
        .find(|d| d.id == request.drive_id)
        .ok_or_else(|| FlashError::new(FlashErrorKind::DriveNotFound, &request.drive_id))?;
    let image = inspect_image(&request.image_path).map_err(|e| match e {
        InspectError::Unreadable(e) => {
            FlashError::new(FlashErrorKind::ImageUnreadable, e.to_string())
        }
        InspectError::NotAnImage => {
            FlashError::new(FlashErrorKind::Unsupported, "not a disk image")
        }
    })?;
    let plan = plan_flash_with(&image, &drive, tuning, &request.options).map_err(|e| match e {
        PlanError::SystemDrive => FlashError::new(FlashErrorKind::SystemDrive, e.to_string()),
        PlanError::DriveTooSmall => FlashError::new(FlashErrorKind::DriveTooSmall, e.to_string()),
    })?;
    if plan.write_mode == WriteMode::Extract {
        return Extract {
            image_path: &request.image_path,
            plan: &plan,
            drive: &drive,
            enumerator,
            access,
            cancel,
            tuning,
            customization: request.customization.clone(),
        }
        .run(emit);
    }
    let mut source = ImageSource::open(&request.image_path)
        .map_err(|e| FlashError::new(FlashErrorKind::ImageUnreadable, e.to_string()))?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }

    access.unmount(&drive).map_err(access_error)?;
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }
    // The authorization prompt blocks in here: a cancel pressed meanwhile is honoured as
    // soon as the Drive is open, before a single byte is written.
    let pushed = PushedProgress::new();
    let mut target = PushingTarget::new(
        access.open(&drive).map_err(access_error)?,
        tuning.push_every_bytes,
        pushed.clone(),
    );
    if cancel.is_cancelled() {
        return Ok(Outcome::Cancelled);
    }

    emit(FlashEvent::PhaseStarted(FlashPhase::Writing));
    let started = Instant::now();
    // The progress counts decompressed bytes when the Image records its size, otherwise the
    // bytes of the file read so far against the file's size.
    let measure_decompressed = image.size_is_exact;
    let mut total = if measure_decompressed {
        plan.image_size_bytes
    } else {
        image.size_bytes
    };
    let mut buffer = vec![0u8; CHUNK];
    let mut done = 0u64;
    let mut last_report: Option<Instant> = None;
    // A write that fails because the Drive was unplugged is reported as such.
    let write_failed = |e: io::Error| {
        let still_connected = enumerator
            .list()
            .map(|drives| drives.iter().any(|d| d.id == drive.id))
            .unwrap_or(true);
        let kind = if still_connected {
            FlashErrorKind::WriteFailed
        } else {
            FlashErrorKind::DriveRemoved
        };

        FlashError::new(kind, e.to_string())
    };

    emit(progress(FlashPhase::Writing, 0, total, started));
    let mut written = 0u64;
    loop {
        if cancel.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }
        let read = source
            .read(&mut buffer)
            .map_err(|e| FlashError::new(FlashErrorKind::ImageUnreadable, e.to_string()))?;
        if read == 0 {
            // The Image's own end is the only trustworthy one: the recorded size may be off.
            if measure_decompressed
                && written < plan.image_size_bytes
                && image.compression.is_none()
            {
                return Err(FlashError::new(
                    FlashErrorKind::ImageUnreadable,
                    "the Image ended early",
                ));
            }
            break;
        }
        // A compressed Image of unknown size passed the pre-check on its file size alone: its
        // real size shows up here, before a byte goes past the end of the Drive.
        if written + read as u64 > drive.size_bytes {
            return Err(FlashError::new(
                FlashErrorKind::DriveTooSmall,
                format!(
                    "the decompressed Image is larger than the Drive ({} bytes)",
                    drive.size_bytes
                ),
            ));
        }
        target.write_all(&buffer[..read]).map_err(write_failed)?;
        written += read as u64;
        done = if measure_decompressed {
            written
        } else {
            source.consumed_bytes()
        };
        total = total.max(done);
        // The target pushes by itself every `push_every_bytes`; the progress only counts what
        // that has already carried to the Drive.
        let pushed_done = pushed.mark(done);
        if last_report.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) {
            last_report = Some(Instant::now());
            emit(progress(FlashPhase::Writing, pushed_done, total, started));
        }
    }

    let total = if measure_decompressed {
        written.max(total)
    } else {
        total.max(done)
    };
    // The last push: only what the bound left over, then everything is on the Drive.
    pushed.mark(total);
    target.sync().map_err(write_failed)?;
    emit(progress(FlashPhase::Writing, total, total, started));
    if request.verify {
        match verify(&request.image_path, &mut target, written, cancel, emit)? {
            Outcome::Cancelled => return Ok(Outcome::Cancelled),
            Outcome::Done => {}
        }
    }
    emit(FlashEvent::PhaseStarted(FlashPhase::Finishing));
    drop(target);
    access.eject(&drive).map_err(access_error)?;

    Ok(Outcome::Done)
}

/// Rereads the first `total` (decompressed) bytes of the Drive and compares them with the Image.
fn verify(
    image_path: &std::path::Path,
    target: &mut dyn DriveTarget,
    total: u64,
    cancel: &CancelToken,
    emit: &mut dyn FnMut(FlashEvent),
) -> Result<Outcome, FlashError> {
    emit(FlashEvent::PhaseStarted(FlashPhase::Verifying));
    let started = Instant::now();
    let read_failed = |e: io::Error| FlashError::new(FlashErrorKind::WriteFailed, e.to_string());
    // A compressed Image cannot seek: decompress it again from the start.
    let mut source = ImageSource::open(image_path)
        .map_err(|e| FlashError::new(FlashErrorKind::ImageUnreadable, e.to_string()))?;
    // The data just written is still in the OS cache: read the hardware, not that copy.
    target.sync().map_err(read_failed)?;
    target.discard_cache().map_err(read_failed)?;
    target.seek(SeekFrom::Start(0)).map_err(read_failed)?;

    let mut expected = vec![0u8; CHUNK];
    let mut actual = vec![0u8; CHUNK];
    let mut done = 0u64;
    let mut last_report: Option<Instant> = None;

    emit(progress(FlashPhase::Verifying, 0, total, started));
    while done < total {
        if cancel.is_cancelled() {
            return Ok(Outcome::Cancelled);
        }
        let want = CHUNK.min((total - done) as usize);
        source
            .read_exact(&mut expected[..want])
            .map_err(|e| FlashError::new(FlashErrorKind::ImageUnreadable, e.to_string()))?;
        target
            .read_exact(&mut actual[..want])
            .map_err(read_failed)?;
        if let Some(at) = expected[..want]
            .iter()
            .zip(&actual[..want])
            .position(|(a, b)| a != b)
        {
            return Err(FlashError::new(
                FlashErrorKind::VerificationFailed,
                format!(
                    "the Drive differs from the Image at byte {}",
                    done + at as u64
                ),
            ));
        }
        done += want as u64;
        if last_report.is_none_or(|t| t.elapsed() >= PROGRESS_EVERY) {
            last_report = Some(Instant::now());
            emit(progress(FlashPhase::Verifying, done, total, started));
        }
    }
    emit(progress(FlashPhase::Verifying, total, total, started));

    Ok(Outcome::Done)
}

pub(super) fn progress(phase: FlashPhase, done: u64, total: u64, started: Instant) -> FlashEvent {
    FlashEvent::Progress {
        phase,
        bytes_done: done,
        bytes_total: total,
        elapsed: started.elapsed(),
    }
}

pub(super) fn access_error(error: AccessError) -> FlashError {
    let kind = match &error {
        AccessError::Denied => FlashErrorKind::AccessDenied,
        AccessError::Unmount(_) => FlashErrorKind::UnmountFailed,
        AccessError::Eject(_) => FlashErrorKind::EjectFailed,
        AccessError::Open(_) => FlashErrorKind::WriteFailed,
        AccessError::Unsupported => FlashErrorKind::Unsupported,
        AccessError::Unavailable(_) => FlashErrorKind::AccessUnavailable,
    };

    FlashError::new(kind, error.to_string())
}
