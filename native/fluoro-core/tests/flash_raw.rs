//! Seam A: a Raw Flash through the core's public API, onto a file-backed Drive.

mod common;

use std::fs;
use std::path::Path;
use std::sync::{Arc, Mutex};

use common::*;
use fluoro_core::{
    start_flash, CancelToken, Drive, FakeDriveEnumerator, FileDriveAccess, FlashErrorKind,
    FlashEvent, FlashPhase, FlashRequest,
};

fn drive_on(path: &Path, size: u64, system: bool) -> Drive {
    Drive {
        id: "stick".into(),
        name: "Stick".into(),
        size_bytes: size,
        device_path: path.to_string_lossy().into_owned(),
        removable: true,
        usb: true,
        system,
    }
}

fn flash(image: &Path, drive: Drive, access: &FileDriveAccess) -> Vec<FlashEvent> {
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let handle = start_flash(
        FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: drive.id.clone(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        Arc::new(FakeDriveEnumerator::new(vec![drive])),
        Arc::new(access.clone()),
        Box::new(move |e| sink.lock().unwrap().push(e)),
    );
    handle.join();
    let events = events.lock().unwrap().clone();
    events
}

#[test]
fn a_hybrid_image_is_copied_byte_for_byte_and_the_drive_is_ejected() {
    let dir = temp_dir("raw-ok");
    let bytes = linux_hybrid_iso();
    let image = write_fixture(&dir, "linux.iso", &bytes);
    let device = dir.join("drive.img");
    fs::write(&device, vec![0xAA; bytes.len() + 4096]).unwrap();
    let access = FileDriveAccess::new();

    let events = flash(&image, drive_on(&device, 1 << 30, false), &access);

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded));
    let written = fs::read(&device).unwrap();
    assert_eq!(&written[..bytes.len()], &bytes[..]);
    assert_eq!(
        written.len(),
        bytes.len() + 4096,
        "bytes past the Image are untouched"
    );
    assert_eq!(access.calls(), ["unmount", "open", "eject"]);
}

#[test]
fn events_walk_the_phases_and_progress_reaches_the_total() {
    let dir = temp_dir("raw-events");
    let bytes = linux_hybrid_iso();
    let image = write_fixture(&dir, "linux.iso", &bytes);
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();

    let events = flash(
        &image,
        drive_on(&device, 1 << 30, false),
        &FileDriveAccess::new(),
    );

    let phases: Vec<_> = events
        .iter()
        .filter_map(|e| match e {
            FlashEvent::PhaseStarted(p) => Some(*p),
            _ => None,
        })
        .collect();
    assert_eq!(
        phases,
        [
            FlashPhase::Preparing,
            FlashPhase::Writing,
            FlashPhase::Finishing
        ]
    );
    let last_progress = events
        .iter()
        .rev()
        .find_map(|e| match e {
            FlashEvent::Progress {
                phase: FlashPhase::Writing,
                bytes_done,
                bytes_total,
                ..
            } => Some((*bytes_done, *bytes_total)),
            _ => None,
        })
        .unwrap();
    assert_eq!(last_progress, (bytes.len() as u64, bytes.len() as u64));
}

#[test]
fn the_system_disk_is_refused_before_anything_is_touched() {
    let dir = temp_dir("raw-system");
    let image = write_fixture(&dir, "linux.iso", &linux_hybrid_iso());
    let device = dir.join("drive.img");
    fs::write(&device, vec![0x55; 8192]).unwrap();
    let access = FileDriveAccess::new();

    let events = flash(&image, drive_on(&device, 1 << 30, true), &access);

    assert!(matches!(
        events.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::SystemDrive
    ));
    assert!(access.calls().is_empty());
    assert_eq!(fs::read(&device).unwrap(), vec![0x55; 8192]);
}

#[test]
fn a_drive_too_small_or_unknown_fails_cleanly() {
    let dir = temp_dir("raw-small");
    let image = write_fixture(&dir, "linux.iso", &linux_hybrid_iso());
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();

    let small = flash(
        &image,
        drive_on(&device, 1024, false),
        &FileDriveAccess::new(),
    );
    assert!(matches!(
        small.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::DriveTooSmall
    ));

    let missing = Arc::new(Mutex::new(Vec::new()));
    let sink = missing.clone();
    start_flash(
        FlashRequest {
            image_path: image,
            drive_id: "nope".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        Arc::new(FakeDriveEnumerator::new(vec![])),
        Arc::new(FileDriveAccess::new()),
        Box::new(move |e| sink.lock().unwrap().push(e)),
    )
    .join();
    assert!(matches!(
        missing.lock().unwrap().last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::DriveNotFound
    ));
}

#[test]
fn a_cancelled_flash_ends_with_cancelled_and_never_ejects() {
    let dir = temp_dir("raw-cancel2");
    let image = write_fixture(&dir, "linux.iso", &linux_hybrid_iso());
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();
    let access = FileDriveAccess::new();
    let token = CancelToken::new();
    token.cancel();
    let mut events = Vec::new();

    fluoro_core::run_flash(
        &FlashRequest {
            image_path: image,
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        &FakeDriveEnumerator::new(vec![drive_on(&device, 1 << 30, false)]),
        &access,
        &token,
        &mut |e| events.push(e),
    );

    assert_eq!(events.last(), Some(&FlashEvent::Cancelled));
    assert!(!access.calls().contains(&"eject".to_string()));
}

#[test]
fn an_image_spanning_several_chunks_is_copied_intact() {
    let dir = temp_dir("raw-big");
    let mut bytes = linux_hybrid_iso();
    // Several 4 MiB chunks plus a ragged tail, with a recognisable pattern.
    let base = bytes.len();
    bytes.extend((0..9 * 1024 * 1024 + 123).map(|i| (i % 251) as u8));
    let image = write_fixture(&dir, "big.iso", &bytes);
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();

    let events = flash(
        &image,
        drive_on(&device, 1 << 30, false),
        &FileDriveAccess::new(),
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded));
    assert!(bytes.len() > base);
    assert_eq!(fs::read(&device).unwrap(), bytes);
}
