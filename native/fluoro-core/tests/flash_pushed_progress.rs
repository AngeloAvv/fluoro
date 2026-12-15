//! Seam A: the data written to the Drive but not yet pushed to the hardware never exceeds a
//! fixed bound, and progress only counts data that was pushed (ticket 18). A recording
//! Drive stands in for the page cache: it sees every write and every `sync`.

mod common;

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use common::*;
use fluoro_core::{
    run_flash_tuned, AccessError, CancelToken, Customization, Drive, DriveAccess, DriveTarget,
    FakeDriveEnumerator, FlashEvent, FlashPhase, FlashRequest, FlashTuning, PUSH_EVERY_BYTES,
};

/// A few tens of MiB: a few seconds of a slow USB stick.
const _: () = assert!(PUSH_EVERY_BYTES >= 16 << 20 && PUSH_EVERY_BYTES <= 64 << 20);

#[derive(Default)]
struct Log {
    /// Bytes written since the last `sync`.
    unpushed: u64,
    max_unpushed: u64,
    /// Bytes written before the last `sync`: what reached the hardware.
    pushed: u64,
    written: u64,
    syncs: u64,
    /// `pushed` when each event was emitted, next to the event.
    seen: Vec<(FlashEvent, u64, u64)>,
}

#[derive(Clone, Default)]
struct RecordingAccess {
    log: Arc<Mutex<Log>>,
}

struct RecordingTarget {
    file: File,
    log: Arc<Mutex<Log>>,
}

impl Read for RecordingTarget {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.read(buf)
    }
}

impl Seek for RecordingTarget {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}

impl Write for RecordingTarget {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let n = self.file.write(buf)?;
        // A Drive takes time: without it the engine's progress throttle (100 ms) would skip
        // every event between the first and the last.
        std::thread::sleep(std::time::Duration::from_millis(20));
        let mut log = self.log.lock().unwrap();
        log.unpushed += n as u64;
        log.written += n as u64;
        log.max_unpushed = log.max_unpushed.max(log.unpushed);
        Ok(n)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl DriveTarget for RecordingTarget {
    fn sync(&mut self) -> io::Result<()> {
        let mut log = self.log.lock().unwrap();
        log.pushed += log.unpushed;
        log.unpushed = 0;
        log.syncs += 1;
        Ok(())
    }

    fn discard_cache(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl DriveAccess for RecordingAccess {
    fn unmount(&self, _: &Drive) -> Result<(), AccessError> {
        Ok(())
    }

    fn open(&self, drive: &Drive) -> Result<Box<dyn DriveTarget>, AccessError> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&drive.device_path)
            .map_err(|e| AccessError::Open(e.to_string()))?;
        Ok(Box::new(RecordingTarget {
            file,
            log: self.log.clone(),
        }))
    }

    fn eject(&self, _: &Drive) -> Result<(), AccessError> {
        Ok(())
    }
}

fn drive_on(path: &Path, size: u64) -> Drive {
    Drive {
        id: "stick".into(),
        name: "Stick".into(),
        size_bytes: size,
        device_path: path.to_string_lossy().into_owned(),
        removable: true,
        usb: true,
        system: false,
    }
}

/// Flashes `image` onto a blank file of `drive_bytes`; returns the log and the events.
fn flash(image: &Path, drive_bytes: u64, tuning: &FlashTuning) -> (Log, Vec<FlashEvent>) {
    let dir = image.parent().unwrap();
    let drive_file = dir.join("drive.img");
    File::create(&drive_file)
        .unwrap()
        .set_len(drive_bytes)
        .unwrap();
    let access = RecordingAccess::default();
    let log = access.log.clone();
    let mut events = Vec::new();
    run_flash_tuned(
        &FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: "stick".into(),
            verify: false,
            customization: Customization::default(),
            options: Default::default(),
        },
        &FakeDriveEnumerator::new(vec![drive_on(&drive_file, drive_bytes)]),
        &access,
        &CancelToken::new(),
        tuning,
        &mut |event| {
            let mut log = log.lock().unwrap();
            let (pushed, written) = (log.pushed, log.written);
            log.seen.push((event.clone(), pushed, written));
            events.push(event);
        },
    );
    let log = std::mem::take(&mut *log.lock().unwrap());
    (log, events)
}

fn assert_bounded(log: &Log, bound: u64) {
    assert!(
        log.max_unpushed <= bound,
        "{} bytes were unpushed at once, the bound is {bound}",
        log.max_unpushed
    );
    assert!(
        log.syncs > log.written / bound,
        "{} syncs for {} bytes written",
        log.syncs,
        log.written
    );
}

/// Every progress event of `phases` counts at most what was pushed since its phase started
/// (whatever the Drive was given before, such as the partition table, does not count for it).
fn assert_progress_follows_the_drive(log: &Log, phases: &[FlashPhase]) {
    let mut checked = 0;
    let mut written_at_start = 0;
    for (event, pushed, written) in &log.seen {
        match event {
            FlashEvent::PhaseStarted(_) => written_at_start = *written,
            FlashEvent::Progress {
                phase, bytes_done, ..
            } if phases.contains(phase) => {
                checked += 1;
                let pushed_in_phase = pushed.saturating_sub(written_at_start);
                assert!(
                    *bytes_done <= pushed_in_phase,
                    "{phase:?} reported {bytes_done} bytes, only {pushed_in_phase} were pushed"
                );
            }
            _ => {}
        }
    }
    assert!(checked > 2, "{checked} progress events were checked");
}

fn finishing_starts_with_at_most(log: &Log, bound: u64) {
    let (_, pushed, written) = log
        .seen
        .iter()
        .find(|(e, _, _)| *e == FlashEvent::PhaseStarted(FlashPhase::Finishing))
        .expect("Finishing started");
    assert!(
        written - pushed <= bound,
        "Finishing had {} bytes to push, the bound is {bound}",
        written - pushed
    );
}

fn small_bound(bytes: u64) -> FlashTuning {
    FlashTuning {
        push_every_bytes: bytes,
        ..FlashTuning::default()
    }
}

#[test]
fn a_raw_flash_never_leaves_more_than_the_bound_unpushed_and_progress_follows() {
    let dir = temp_dir("pushed-raw");
    let mut bytes = linux_hybrid_iso();
    bytes.extend(noise(3 * 1024 * 1024 + 77, 9));
    let image = write_fixture(&dir, "big.iso", &bytes);

    let (log, events) = flash(&image, 1 << 30, &small_bound(256 * 1024));

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    assert_eq!(
        fs::read(dir.join("drive.img")).unwrap()[..bytes.len()],
        bytes
    );
    assert_bounded(&log, 256 * 1024);
    assert_progress_follows_the_drive(&log, &[FlashPhase::Writing]);
    finishing_starts_with_at_most(&log, 256 * 1024);
}

#[test]
fn a_raw_flash_with_the_default_bound_pushes_every_few_tens_of_mib() {
    let dir = temp_dir("pushed-raw-default");
    let mut bytes = linux_hybrid_iso();
    bytes.extend(noise(70 * 1024 * 1024, 3));
    let image = write_fixture(&dir, "big.iso", &bytes);

    let (log, events) = flash(&image, 1 << 30, &FlashTuning::default());

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    assert_bounded(&log, PUSH_EVERY_BYTES);
    assert_progress_follows_the_drive(&log, &[FlashPhase::Writing]);
    finishing_starts_with_at_most(&log, PUSH_EVERY_BYTES);
}

#[test]
fn a_raw_flash_of_a_compressed_image_counts_pushed_bytes_too() {
    use flate2::write::GzEncoder;

    let dir = temp_dir("pushed-raw-gz");
    let mut bytes = linux_hybrid_iso();
    bytes.extend(noise(2 * 1024 * 1024, 5));
    let mut encoder = GzEncoder::new(Vec::new(), flate2::Compression::fast());
    encoder.write_all(&bytes).unwrap();
    let image = write_fixture(&dir, "big.iso.gz", &encoder.finish().unwrap());

    let (log, events) = flash(&image, 1 << 30, &small_bound(256 * 1024));

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    assert_bounded(&log, 256 * 1024);
    // The progress counts the compressed file: it cannot run ahead of the data pushed either,
    // which is at least as many bytes as the file the progress is read from.
    assert_progress_follows_the_drive(&log, &[FlashPhase::Writing]);
}

fn windows_image(dir: &Path) -> std::path::PathBuf {
    let install_wim = build_wim(
        &noise(400, 50),
        &(0..5)
            .map(|i| noise(60_000 + i * 1000, i as u8))
            .collect::<Vec<_>>(),
    );
    let spec = ImageSpec {
        label: "CCCOMA_X64FRE_EN-US_DV9",
        udf: true,
        hybrid: false,
        root: vec![
            file("bootmgr", &noise(5000, 1)),
            file("setup.exe", &noise(150_000, 2)),
            Node::Dir("boot", vec![file("bcd", &noise(3000, 3))]),
            Node::Dir(
                "sources",
                vec![
                    file("boot.wim", &noise(150_000, 5)),
                    Node::File {
                        name: "install.wim",
                        data: install_wim,
                        declared: None,
                    },
                ],
            ),
        ],
    };
    write_fixture(dir, "windows.iso", &build_image(&spec))
}

#[test]
fn an_extract_flash_never_leaves_more_than_the_bound_unpushed_and_progress_follows() {
    let dir = temp_dir("pushed-extract");
    let image = windows_image(&dir);

    let (log, events) = flash(&image, 64 << 20, &small_bound(64 * 1024));

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    assert_bounded(&log, 64 * 1024);
    assert_progress_follows_the_drive(&log, &[FlashPhase::Copying]);
    // Copying ends with a push: Finishing starts with nothing left to push (the FAT tables
    // are written during Finishing).
    finishing_starts_with_at_most(&log, 0);
}

#[test]
fn splitting_the_install_wim_counts_pushed_bytes_too() {
    let dir = temp_dir("pushed-split");
    let image = windows_image(&dir);
    let tuning = FlashTuning {
        fat32_max_file_bytes: 200_000,
        wim_part_bytes: 150_000,
        push_every_bytes: 64 * 1024,
        ..FlashTuning::default()
    };

    let (log, events) = flash(&image, 64 << 20, &tuning);

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    assert!(events.contains(&FlashEvent::PhaseStarted(FlashPhase::Splitting)));
    assert_bounded(&log, 64 * 1024);
    assert_progress_follows_the_drive(&log, &[FlashPhase::Copying, FlashPhase::Splitting]);
}
