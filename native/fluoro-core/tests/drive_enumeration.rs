//! Seam A: Drive enumeration through the core's public API, against the fake enumerator.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use fluoro_core::{Drive, DriveEnumerator, FakeDriveEnumerator};

fn stick(name: &str) -> Drive {
    Drive {
        id: name.into(),
        name: name.into(),
        size_bytes: 16_000_000_000,
        device_path: format!("/dev/{name}"),
        removable: true,
        usb: true,
        system: false,
    }
}

#[test]
fn lists_the_connected_drives() {
    let enumerator = FakeDriveEnumerator::new(vec![stick("sdb")]);

    assert_eq!(enumerator.list().unwrap(), vec![stick("sdb")]);
}

#[test]
fn watchers_are_told_when_a_drive_is_plugged_in_until_the_watch_is_dropped() {
    let enumerator = FakeDriveEnumerator::new(vec![]);
    let calls = Arc::new(AtomicUsize::new(0));
    let counter = calls.clone();
    let watch = enumerator
        .watch(Box::new(move || {
            counter.fetch_add(1, Ordering::SeqCst);
        }))
        .unwrap();

    enumerator.set(vec![stick("sdb")]);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(enumerator.list().unwrap().len(), 1);

    drop(watch);
    enumerator.set(vec![]);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
