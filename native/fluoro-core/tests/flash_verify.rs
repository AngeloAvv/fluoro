//! Seam A: Verification after a Raw Flash, through the core's public API, onto file-backed
//! Drives (one of them deliberately corrupted).

mod common;

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use common::*;
use fluoro_core::{
    start_flash, Drive, FakeDriveEnumerator, FileDriveAccess, FlashErrorKind, FlashEvent,
    FlashPhase, FlashRequest,
};

fn drive_on(path: &Path) -> Drive {
    Drive {
        id: "stick".into(),
        name: "Stick".into(),
        size_bytes: 1 << 30,
        device_path: path.to_string_lossy().into_owned(),
        removable: true,
        usb: true,
        system: false,
    }
}

fn flash(image: &Path, device: &Path, verify: bool, access: &FileDriveAccess) -> Vec<FlashEvent> {
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    start_flash(
        FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: "stick".into(),
            verify,
            customization: Default::default(),
            options: Default::default(),
        },
        Arc::new(FakeDriveEnumerator::new(vec![drive_on(device)])),
        Arc::new(access.clone()),
        Box::new(move |e| sink.lock().unwrap().push(e)),
    )
    .join();
    let events = events.lock().unwrap().clone();
    events
}

fn phases(events: &[FlashEvent]) -> Vec<FlashPhase> {
    events
        .iter()
        .filter_map(|e| match e {
            FlashEvent::PhaseStarted(p) => Some(*p),
            _ => None,
        })
        .collect()
}

fn big_image() -> Vec<u8> {
    let mut bytes = linux_hybrid_iso();
    bytes.extend((0..9 * 1024 * 1024 + 77).map(|i| (i % 251) as u8));
    bytes
}

#[test]
fn a_correct_drive_passes_verification_as_its_own_phase_with_progress() {
    let dir = temp_dir("verify-ok");
    let bytes = big_image();
    let image = write_fixture(&dir, "linux.iso", &bytes);
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();

    let events = flash(&image, &device, true, &FileDriveAccess::new());

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded));
    assert_eq!(
        phases(&events),
        [
            FlashPhase::Preparing,
            FlashPhase::Writing,
            FlashPhase::Verifying,
            FlashPhase::Finishing
        ]
    );
    let verify_progress: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            FlashEvent::Progress {
                phase: FlashPhase::Verifying,
                bytes_done,
                bytes_total,
                ..
            } => Some((*bytes_done, *bytes_total)),
            _ => None,
        })
        .collect();
    let total = bytes.len() as u64;
    assert_eq!(verify_progress.first(), Some(&(0, total)));
    assert_eq!(verify_progress.last(), Some(&(total, total)));
}

#[test]
fn a_corrupted_drive_fails_verification_and_is_not_ejected() {
    let dir = temp_dir("verify-corrupt");
    let bytes = big_image();
    let image = write_fixture(&dir, "linux.iso", &bytes);
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();
    // A bit flips in the second chunk, as a faulty stick would do.
    let access = FileDriveAccess::corrupting_byte_at(5 * 1024 * 1024);

    let events = flash(&image, &device, true, &access);

    assert!(matches!(
        events.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::VerificationFailed
    ));
    assert!(!access.calls().contains(&"eject".to_string()));
}

/// Story 59: the read-back must come from the hardware. A Drive whose page cache still holds
/// what was written (and not what was stored) must be caught, so the engine has to drop the
/// cache before it reads.
#[test]
fn verification_reads_the_drive_and_not_what_the_page_cache_remembers() {
    let dir = temp_dir("verify-cache");
    let image = write_fixture(&dir, "linux.iso", &big_image());
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();
    let access = FileDriveAccess::corrupting_byte_behind_a_page_cache(5 * 1024 * 1024);

    let events = flash(&image, &device, true, &access);

    assert!(matches!(
        events.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::VerificationFailed
    ));
    assert!(!access.calls().contains(&"eject".to_string()));
}

#[test]
fn without_verification_the_read_back_is_skipped_and_corruption_goes_unnoticed() {
    let dir = temp_dir("verify-off");
    let image = write_fixture(&dir, "linux.iso", &big_image());
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();
    let access = FileDriveAccess::corrupting_byte_at(5 * 1024 * 1024);

    let events = flash(&image, &device, false, &access);

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded));
    assert_eq!(
        phases(&events),
        [
            FlashPhase::Preparing,
            FlashPhase::Writing,
            FlashPhase::Finishing
        ]
    );
}
