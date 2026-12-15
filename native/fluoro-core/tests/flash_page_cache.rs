//! The kernel really holds at most the bound of unwritten data while a Flash runs (ticket 18).
//!
//! Seam A's recording Drive counts pushes, not what the kernel does with them, so a push
//! that did not flush would pass there. These tests flash onto a regular file on a disk (not
//! tmpfs: it has no dirty pages) and read `Dirty` in `/proc/meminfo` while the Flash runs.
//!
//! Limits: `Dirty` is system-wide, so other writers add noise (the slack covers a few tens of
//! MB) and the tests are `#[ignore]`d: run them on a quiet machine, with
//! `cargo test --release --test flash_page_cache -- --ignored --nocapture`. A file is not a
//! block device: they prove the engine pushes and `fdatasync` flushes, not what a particular
//! USB stack does. Set `FLUORO_PAGE_CACHE_IMAGE` to a Windows Image to measure `Extract`
//! including Splitting (the default Image is a Linux hybrid one, `Raw`).
#![cfg(target_os = "linux")]

mod common;

use std::fs::File;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use fluoro_core::{
    run_flash_tuned, CancelToken, Customization, Drive, FakeDriveEnumerator, FileDriveAccess,
    FlashEvent, FlashRequest, FlashTuning, PUSH_EVERY_BYTES,
};

/// What the noise of a running desktop may add to the bound.
const SLACK_BYTES: u64 = 96 << 20;
const IMAGE_BYTES: usize = 600 << 20;

fn dirty_bytes() -> u64 {
    let meminfo = std::fs::read_to_string("/proc/meminfo").unwrap();
    let line = meminfo.lines().find(|l| l.starts_with("Dirty:")).unwrap();

    line.split_whitespace()
        .nth(1)
        .unwrap()
        .parse::<u64>()
        .unwrap()
        * 1024
}

/// Flashes and returns the most `Dirty` grew beyond its starting level, per phase.
fn flash_and_watch(tuning: &FlashTuning) -> Vec<(String, u64)> {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("page-cache");
    std::fs::create_dir_all(&dir).unwrap();
    let image = std::env::var("FLUORO_PAGE_CACHE_IMAGE")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            let mut bytes = linux_hybrid_iso();
            bytes.extend(noise(IMAGE_BYTES, 4));
            write_fixture(&dir, "big.iso", &bytes)
        });
    let size = 12u64 << 30;
    let drive_file = dir.join("drive.img");
    File::create(&drive_file).unwrap().set_len(size).unwrap();

    let phase = Arc::new(Mutex::new("Preparing".to_string()));
    let peaks: Arc<Mutex<Vec<(String, u64)>>> = Arc::default();
    let stop = Arc::new(AtomicBool::new(false));
    let baseline = dirty_bytes();
    let sampler = {
        let (phase, peaks, stop) = (phase.clone(), peaks.clone(), stop.clone());
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let grown = dirty_bytes().saturating_sub(baseline);
                let name = phase.lock().unwrap().clone();
                let mut peaks = peaks.lock().unwrap();
                match peaks.iter_mut().find(|(n, _)| *n == name) {
                    Some(peak) => peak.1 = peak.1.max(grown),
                    None => peaks.push((name, grown)),
                }
                drop(peaks);
                std::thread::sleep(Duration::from_millis(20));
            }
        })
    };

    let mut events = Vec::new();
    run_flash_tuned(
        &FlashRequest {
            image_path: image,
            drive_id: "stick".into(),
            verify: false,
            customization: Customization::default(),
            options: Default::default(),
        },
        &FakeDriveEnumerator::new(vec![Drive {
            id: "stick".into(),
            name: "Stick".into(),
            size_bytes: size,
            device_path: drive_file.to_string_lossy().into_owned(),
            removable: true,
            usb: true,
            system: false,
        }]),
        &FileDriveAccess::new(),
        &CancelToken::new(),
        tuning,
        &mut |event| {
            if let FlashEvent::PhaseStarted(started) = &event {
                *phase.lock().unwrap() = format!("{started:?}");
            }
            events.push(event);
        },
    );
    stop.store(true, Ordering::Relaxed);
    sampler.join().unwrap();
    let _ = std::fs::remove_file(&drive_file);
    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let peaks = std::mem::take(&mut *peaks.lock().unwrap());
    for (name, peak) in &peaks {
        eprintln!("most unwritten data during {name}: {} MB", peak >> 20);
    }

    peaks
}

#[test]
#[ignore = "reads the system-wide Dirty counter: run on a quiet machine"]
fn the_kernel_holds_at_most_the_bound_of_unwritten_data_in_every_phase() {
    for (phase, peak) in flash_and_watch(&FlashTuning::default()) {
        assert!(
            peak <= PUSH_EVERY_BYTES + SLACK_BYTES,
            "{peak} bytes were unwritten during {phase}, the bound is {PUSH_EVERY_BYTES}"
        );
    }
}

/// The instrument must be able to go red: with pushing effectively off, the same Flash leaves
/// far more than the bound in the page cache.
#[test]
#[ignore = "reads the system-wide Dirty counter: run on a quiet machine"]
fn without_pushes_the_page_cache_fills_up() {
    let tuning = FlashTuning {
        push_every_bytes: u64::MAX / 2,
        ..FlashTuning::default()
    };
    let most = flash_and_watch(&tuning)
        .iter()
        .map(|(_, peak)| *peak)
        .max()
        .unwrap();
    assert!(
        most > 4 * (PUSH_EVERY_BYTES + SLACK_BYTES),
        "only {most} bytes were unwritten without pushes"
    );
}
