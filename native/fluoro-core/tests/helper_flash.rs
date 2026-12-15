//! Seam A: the Windows one-shot helper protocol through the core's public API, over
//! in-memory connections. The named pipe and the UAC launch are Windows code; everything
//! that decides who is served and what is refused runs here.

mod common;

use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use common::*;
use fluoro_core::{
    memory_pipe, serve_helper, start_flash_with_runner, AccessError, Drive, DriveAccess,
    DriveTarget, FakeDriveEnumerator, FileDriveAccess, FlashErrorKind, FlashEvent, FlashPhase,
    FlashRequest, HelperConnection, HelperFlashRunner, HelperLauncher, HelperLimits, HelperOutcome,
    InProcessHelperLauncher, MemoryListener,
};

const TOKEN: &str = "s3cret-token";

fn drive_on(path: &Path, system: bool) -> Drive {
    Drive {
        id: "stick".into(),
        name: "Stick".into(),
        size_bytes: 1 << 30,
        device_path: path.to_string_lossy().into_owned(),
        removable: true,
        usb: true,
        system,
    }
}

fn limits() -> HelperLimits {
    HelperLimits {
        connect_timeout: Duration::from_secs(2),
        handshake_timeout: Duration::from_millis(300),
    }
}

/// A Flash performed by the helper, from the app's side. Returns what the app saw.
fn flash_via_helper(
    image: &Path,
    drive: Drive,
    access: &FileDriveAccess,
    verify: bool,
) -> (Vec<FlashEvent>, Vec<HelperOutcome>) {
    let launcher = Arc::new(InProcessHelperLauncher::new(
        Arc::new(FakeDriveEnumerator::new(vec![drive])),
        Arc::new(access.clone()),
    ));
    let runner = Arc::new(HelperFlashRunner::new(Box::new(Shared(launcher.clone()))));
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let handle = start_flash_with_runner(
        FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: "stick".into(),
            verify,
            customization: Default::default(),
            options: Default::default(),
        },
        runner,
        Box::new(move |e| sink.lock().unwrap().push(e)),
    );
    handle.join();
    let seen = events.lock().unwrap().clone();

    (seen, launcher.join_helpers())
}

struct Shared(Arc<InProcessHelperLauncher>);

impl HelperLauncher for Shared {
    fn launch(&self, token: &str) -> Result<Box<dyn HelperConnection>, AccessError> {
        self.0.launch(token)
    }
}

struct Refusing;

impl HelperLauncher for Refusing {
    fn launch(&self, _: &str) -> Result<Box<dyn HelperConnection>, AccessError> {
        Err(AccessError::Denied)
    }
}

fn prepared(
    tag: &str,
    bytes: &[u8],
    device_len: usize,
) -> (std::path::PathBuf, std::path::PathBuf) {
    let dir = temp_dir(tag);
    let image = write_fixture(&dir, "linux.iso", bytes);
    let device = dir.join("drive.img");
    fs::write(&device, vec![0xAA; device_len]).unwrap();

    (image, device)
}

#[test]
fn a_flash_through_the_helper_copies_the_image_and_reports_like_a_local_one() {
    let bytes = linux_hybrid_iso();
    let (image, device) = prepared("helper-ok", &bytes, bytes.len() + 4096);
    let access = FileDriveAccess::new();

    let (events, outcomes) = flash_via_helper(&image, drive_on(&device, false), &access, false);

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded));
    assert_eq!(&fs::read(&device).unwrap()[..bytes.len()], &bytes[..]);
    assert_eq!(access.calls(), ["unmount", "open", "eject"]);
    assert_eq!(outcomes, [HelperOutcome::Flashed]);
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
        .rfind(|e| matches!(e, FlashEvent::Progress { .. }))
        .unwrap();
    assert!(matches!(
        last_progress,
        FlashEvent::Progress { bytes_done, bytes_total, .. } if bytes_done == bytes_total
    ));
}

#[test]
fn a_verified_flash_through_the_helper_reads_the_drive_back_inside_the_helper() {
    let bytes = linux_hybrid_iso();
    let (image, device) = prepared("helper-verify", &bytes, bytes.len() + 4096);
    let access = FileDriveAccess::new();

    let (events, _) = flash_via_helper(&image, drive_on(&device, false), &access, true);

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded));
    assert!(events.contains(&FlashEvent::PhaseStarted(FlashPhase::Verifying)));
}

#[test]
fn the_helper_refuses_the_system_disk_and_never_touches_it() {
    let bytes = linux_hybrid_iso();
    let (image, device) = prepared("helper-system", &bytes, 8192);
    let access = FileDriveAccess::new();

    let (events, outcomes) = flash_via_helper(&image, drive_on(&device, true), &access, false);

    let Some(FlashEvent::Failed(error)) = events.last() else {
        panic!("expected a failure, got {events:?}");
    };
    assert_eq!(error.kind, FlashErrorKind::SystemDrive);
    assert_eq!(fs::read(&device).unwrap(), vec![0xAA; 8192]);
    assert!(access.calls().is_empty());
    assert_eq!(outcomes, [HelperOutcome::Flashed]);
}

#[test]
fn an_unknown_drive_fails_inside_the_helper() {
    let bytes = linux_hybrid_iso();
    let (image, device) = prepared("helper-unknown", &bytes, 8192);
    let launcher = InProcessHelperLauncher::new(
        Arc::new(FakeDriveEnumerator::new(vec![drive_on(&device, false)])),
        Arc::new(FileDriveAccess::new()),
    );
    let mut events = Vec::new();

    fluoro_core::FlashRunner::run(
        &HelperFlashRunner::new(Box::new(launcher)),
        &FlashRequest {
            image_path: image,
            drive_id: "nope".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        &fluoro_core::CancelToken::new(),
        &mut |e| events.push(e),
    );

    assert!(matches!(
        events.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::DriveNotFound
    ));
}

#[test]
fn refusing_the_elevation_prompt_is_access_denied_and_nothing_runs() {
    let mut events = Vec::new();

    fluoro_core::FlashRunner::run(
        &HelperFlashRunner::new(Box::new(Refusing)),
        &FlashRequest {
            image_path: "/nowhere.iso".into(),
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        &fluoro_core::CancelToken::new(),
        &mut |e| events.push(e),
    );

    assert_eq!(
        events.first(),
        Some(&FlashEvent::PhaseStarted(FlashPhase::Preparing))
    );
    assert!(matches!(
        events.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::AccessDenied
    ));
    assert_eq!(events.len(), 2);
}

#[test]
fn cancelling_while_the_user_authorizes_ends_cancelled_before_the_helper_does_anything() {
    let bytes = linux_hybrid_iso();
    let (image, device) = prepared("helper-cancel-early", &bytes, 8192);
    let access = FileDriveAccess::new();
    let launcher = Arc::new(InProcessHelperLauncher::new(
        Arc::new(FakeDriveEnumerator::new(vec![drive_on(&device, false)])),
        Arc::new(access.clone()),
    ));
    let cancel = fluoro_core::CancelToken::new();
    cancel.cancel();
    let mut events = Vec::new();

    fluoro_core::FlashRunner::run(
        &HelperFlashRunner::new(Box::new(Shared(launcher.clone()))),
        &FlashRequest {
            image_path: image,
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        &cancel,
        &mut |e| events.push(e),
    );

    assert_eq!(events.last(), Some(&FlashEvent::Cancelled));
    assert_eq!(launcher.join_helpers(), [HelperOutcome::TimedOut]);
    assert!(access.calls().is_empty());
}

/// A Drive that takes its time, so a cancellation has something to interrupt.
struct SlowAccess(FileDriveAccess);

struct SlowTarget(Box<dyn DriveTarget>);

impl Read for SlowTarget {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.0.read(buf)
    }
}

impl Write for SlowTarget {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        std::thread::sleep(Duration::from_millis(50));
        self.0.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

impl Seek for SlowTarget {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.0.seek(pos)
    }
}

impl DriveTarget for SlowTarget {
    fn sync(&mut self) -> io::Result<()> {
        self.0.sync()
    }

    fn discard_cache(&mut self) -> io::Result<()> {
        self.0.discard_cache()
    }
}

impl DriveAccess for SlowAccess {
    fn unmount(&self, drive: &Drive) -> Result<(), AccessError> {
        self.0.unmount(drive)
    }

    fn open(&self, drive: &Drive) -> Result<Box<dyn DriveTarget>, AccessError> {
        Ok(Box::new(SlowTarget(self.0.open(drive)?)))
    }

    fn eject(&self, drive: &Drive) -> Result<(), AccessError> {
        self.0.eject(drive)
    }
}

#[test]
fn cancelling_a_running_flash_reaches_the_helper_and_ends_cancelled() {
    let mut bytes = linux_hybrid_iso();
    bytes.extend(std::iter::repeat_n(7u8, 80 * 1024 * 1024));
    let (image, device) = prepared("helper-cancel", &bytes, 0);
    let files = FileDriveAccess::new();
    let launcher = Arc::new(InProcessHelperLauncher::new(
        Arc::new(FakeDriveEnumerator::new(vec![drive_on(&device, false)])),
        Arc::new(SlowAccess(files.clone())),
    ));
    let token = Arc::new(Mutex::new(None::<fluoro_core::CancelToken>));
    let events = Arc::new(Mutex::new(Vec::new()));
    let (seen, shared_token) = (events.clone(), token.clone());
    let handle = start_flash_with_runner(
        FlashRequest {
            image_path: image,
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        Arc::new(HelperFlashRunner::new(Box::new(Shared(launcher.clone())))),
        Box::new(move |event| {
            if matches!(event, FlashEvent::Progress { bytes_done, .. } if bytes_done > 0) {
                if let Some(token) = shared_token.lock().unwrap().as_ref() {
                    token.cancel();
                }
            }
            seen.lock().unwrap().push(event);
        }),
    );
    *token.lock().unwrap() = Some(handle.cancel_token());
    handle.join();

    let events = events.lock().unwrap().clone();
    assert_eq!(events.last(), Some(&FlashEvent::Cancelled));
    assert!(!files.calls().contains(&"eject".to_string()));
    assert_eq!(launcher.join_helpers(), [HelperOutcome::Flashed]);
}

// --- What the helper serves -------------------------------------------------------------

fn hello(connection: &mut impl Write, token: &str) {
    let mut frame = vec![0u8];
    frame.extend_from_slice(&(token.len() as u32).to_le_bytes());
    frame.extend_from_slice(token.as_bytes());
    send(connection, &frame);
}

fn start(connection: &mut impl Write, image: &Path, drive: &str) {
    let image = image.to_str().unwrap();
    let mut frame = vec![1u8];
    frame.extend_from_slice(&(image.len() as u32).to_le_bytes());
    frame.extend_from_slice(image.as_bytes());
    frame.extend_from_slice(&(drive.len() as u32).to_le_bytes());
    frame.extend_from_slice(drive.as_bytes());
    // No verification, no Customization bits, no local account (flag, empty name), no regional
    // settings (flag, three empty strings), MBR, no label of its own (flag, empty label).
    frame.extend_from_slice(&[0, 0, 0]);
    frame.extend_from_slice(&0u32.to_le_bytes());
    frame.push(0);
    for _ in 0..3 {
        frame.extend_from_slice(&0u32.to_le_bytes());
    }
    frame.extend_from_slice(&[0, 0]);
    frame.extend_from_slice(&0u32.to_le_bytes());
    send(connection, &frame);
}

fn send(connection: &mut impl Write, payload: &[u8]) {
    let mut frame = (payload.len() as u32).to_le_bytes().to_vec();
    frame.extend_from_slice(payload);
    let _ = connection.write_all(&frame);
}

/// Whether the peer has been dropped without sending anything.
fn closed_silently(connection: &mut impl HelperConnection) -> bool {
    connection.wait_readable(Duration::from_secs(2)).unwrap() && {
        let mut byte = [0u8; 1];
        matches!(connection.read(&mut byte), Ok(0) | Err(_))
    }
}

fn serve(
    mut listener: MemoryListener,
    drive: Drive,
    access: &FileDriveAccess,
) -> std::thread::JoinHandle<HelperOutcome> {
    let access = access.clone();
    std::thread::spawn(move || {
        serve_helper(
            &mut listener,
            TOKEN,
            &FakeDriveEnumerator::new(vec![drive]),
            &access,
            &limits(),
        )
    })
}

#[test]
fn a_connection_without_the_token_is_dropped_and_the_right_one_is_still_served() {
    let bytes = linux_hybrid_iso();
    let (image, device) = prepared("helper-token", &bytes, bytes.len());
    let access = FileDriveAccess::new();
    let (listener, connector) = MemoryListener::new();
    let helper = serve(listener, drive_on(&device, false), &access);

    let mut impostor = connector.connect().unwrap();
    hello(&mut impostor, "guess");
    start(&mut impostor, &image, "stick");
    assert!(closed_silently(&mut impostor));
    let mut silent = connector.connect().unwrap();
    assert!(closed_silently(&mut silent));
    let mut app = connector.connect().unwrap();
    hello(&mut app, TOKEN);
    start(&mut app, &image, "stick");

    assert!(app.wait_readable(Duration::from_secs(5)).unwrap());
    assert_eq!(helper.join().unwrap(), HelperOutcome::Flashed);
    assert_eq!(&fs::read(&device).unwrap()[..bytes.len()], &bytes[..]);
    assert_eq!(access.calls(), ["unmount", "open", "eject"]);
}

#[test]
fn a_request_before_the_hello_is_not_served() {
    let bytes = linux_hybrid_iso();
    let (image, device) = prepared("helper-nohello", &bytes, 8192);
    let access = FileDriveAccess::new();
    let (listener, connector) = MemoryListener::new();
    let helper = serve(listener, drive_on(&device, false), &access);

    let mut app = connector.connect().unwrap();
    start(&mut app, &image, "stick");
    assert!(closed_silently(&mut app));
    drop(connector);

    assert_eq!(helper.join().unwrap(), HelperOutcome::TimedOut);
    assert!(access.calls().is_empty());
    assert_eq!(fs::read(&device).unwrap(), vec![0xAA; 8192]);
}

#[test]
fn an_absurd_frame_length_is_dropped_without_being_allocated() {
    let (listener, connector) = MemoryListener::new();
    let access = FileDriveAccess::new();
    let helper = serve(listener, drive_on(Path::new("/nowhere"), false), &access);

    let mut attacker = connector.connect().unwrap();
    attacker.write_all(&u32::MAX.to_le_bytes()).unwrap();
    assert!(closed_silently(&mut attacker));
    drop(connector);

    assert_eq!(helper.join().unwrap(), HelperOutcome::TimedOut);
}

#[test]
fn a_second_connection_is_never_served_and_the_helper_exits_after_one_flash() {
    let bytes = linux_hybrid_iso();
    let (image, device) = prepared("helper-single", &bytes, bytes.len());
    let access = FileDriveAccess::new();
    let (listener, connector) = MemoryListener::new();
    let helper = serve(listener, drive_on(&device, false), &access);

    let mut first = connector.connect().unwrap();
    let mut second = connector.connect().unwrap();
    hello(&mut first, TOKEN);
    start(&mut first, &image, "stick");
    hello(&mut second, TOKEN);
    start(&mut second, &image, "stick");

    assert_eq!(helper.join().unwrap(), HelperOutcome::Flashed);
    assert!(closed_silently(&mut second));
    assert_eq!(access.calls(), ["unmount", "open", "eject"]);
    // The helper is gone: nobody can connect any more.
    assert!(connector.connect().is_none());
}

#[test]
fn a_helper_nobody_talks_to_gives_up() {
    let (mut listener, _connector) = MemoryListener::new();
    let access = FileDriveAccess::new();

    let outcome = serve_helper(
        &mut listener,
        TOKEN,
        &FakeDriveEnumerator::new(vec![]),
        &access,
        &HelperLimits {
            connect_timeout: Duration::from_millis(100),
            handshake_timeout: Duration::from_millis(100),
        },
    );

    assert_eq!(outcome, HelperOutcome::TimedOut);
}

#[test]
fn an_app_that_vanishes_mid_flash_stops_the_helper() {
    let mut bytes = linux_hybrid_iso();
    bytes.extend(std::iter::repeat_n(7u8, 80 * 1024 * 1024));
    let (image, device) = prepared("helper-vanish", &bytes, 0);
    let files = FileDriveAccess::new();
    let (mut listener, connector) = MemoryListener::new();
    let drive = drive_on(&device, false);
    let access = SlowAccess(files.clone());
    let helper = std::thread::spawn(move || {
        serve_helper(
            &mut listener,
            TOKEN,
            &FakeDriveEnumerator::new(vec![drive]),
            &access,
            &limits(),
        )
    });

    let mut app = connector.connect().unwrap();
    hello(&mut app, TOKEN);
    start(&mut app, &image, "stick");
    assert!(app.wait_readable(Duration::from_secs(5)).unwrap());
    drop(app);

    assert_eq!(helper.join().unwrap(), HelperOutcome::Flashed);
    assert!(!files.calls().contains(&"eject".to_string()));
    assert!(fs::metadata(&device).unwrap().len() < bytes.len() as u64);
}

#[test]
fn memory_pipes_are_duplex_and_end_when_dropped() {
    let (mut a, mut b) = memory_pipe();

    a.write_all(b"ping").unwrap();
    let mut got = [0u8; 4];
    b.read_exact(&mut got).unwrap();
    b.write_all(b"pong").unwrap();
    a.read_exact(&mut got).unwrap();
    drop(b);

    assert_eq!(&got, b"pong");
    assert!(a.write_all(b"x").is_err());
}
