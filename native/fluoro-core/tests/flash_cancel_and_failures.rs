//! Seam A: a Flash that is cancelled, or that fails, through the core's public API. In
//! every case the core only stops: it never touches the Drive afterwards.

mod common;

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;
use std::sync::{Arc, Mutex};

use common::*;
use fluoro_core::{
    run_flash, AccessError, CancelToken, Drive, DriveAccess, DriveTarget, FakeDriveEnumerator,
    FlashErrorKind, FlashEvent, FlashPhase, FlashRequest,
};

type Calls = Arc<Mutex<Vec<String>>>;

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

/// A multi-chunk Image (several 4 MiB chunks), so a Flash has time to be stopped.
fn big_image(dir: &Path) -> (std::path::PathBuf, usize) {
    let mut bytes = linux_hybrid_iso();
    bytes.extend((0..13 * 1024 * 1024).map(|i| (i % 251) as u8));
    (write_fixture(dir, "big.iso", &bytes), bytes.len())
}

/// A target that misbehaves: it cancels the Flash, or loses the Drive, after `after` writes.
struct Scripted {
    file: File,
    writes: usize,
    after: usize,
    on_trigger: Box<dyn FnMut() -> Option<io::Error> + Send>,
}

impl Read for Scripted {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.file.read(buf)
    }
}
impl Seek for Scripted {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.file.seek(pos)
    }
}
impl Write for Scripted {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        if self.writes >= self.after {
            if let Some(error) = (self.on_trigger)() {
                return Err(error);
            }
        }
        self.writes += 1;
        self.file.write(buf)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
impl DriveTarget for Scripted {
    fn sync(&mut self) -> io::Result<()> {
        Ok(())
    }

    fn discard_cache(&mut self) -> io::Result<()> {
        Ok(())
    }
}

struct ScriptedAccess {
    calls: Calls,
    open: Box<dyn Fn() -> Result<Box<dyn DriveTarget>, AccessError> + Send + Sync>,
}

impl DriveAccess for ScriptedAccess {
    fn unmount(&self, _: &Drive) -> Result<(), AccessError> {
        self.calls.lock().unwrap().push("unmount".into());
        Ok(())
    }
    fn open(&self, _: &Drive) -> Result<Box<dyn DriveTarget>, AccessError> {
        self.calls.lock().unwrap().push("open".into());
        (self.open)()
    }
    fn eject(&self, _: &Drive) -> Result<(), AccessError> {
        self.calls.lock().unwrap().push("eject".into());
        Ok(())
    }
}

fn run(
    image: &Path,
    enumerator: &FakeDriveEnumerator,
    access: &ScriptedAccess,
    token: &CancelToken,
) -> Vec<FlashEvent> {
    let mut events = Vec::new();
    run_flash(
        &FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        enumerator,
        access,
        token,
        &mut |e| events.push(e),
    );
    events
}

fn scripted_open(
    device: &Path,
    after: usize,
    on_trigger: impl Fn() -> Option<io::Error> + Send + Sync + Clone + 'static,
) -> Box<dyn Fn() -> Result<Box<dyn DriveTarget>, AccessError> + Send + Sync> {
    let device = device.to_path_buf();

    Box::new(move || {
        let trigger = on_trigger.clone();
        Ok(Box::new(Scripted {
            file: fs::OpenOptions::new()
                .write(true)
                .read(true)
                .open(&device)
                .unwrap(),
            writes: 0,
            after,
            on_trigger: Box::new(trigger),
        }))
    })
}

#[test]
fn cancelling_mid_write_stops_before_the_end_and_never_ejects() {
    let dir = temp_dir("cancel-mid");
    let (image, len) = big_image(&dir);
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();
    let token = CancelToken::new();
    let calls: Calls = Default::default();
    let trigger = token.clone();
    let access = ScriptedAccess {
        calls: calls.clone(),
        open: scripted_open(&device, 1, move || {
            trigger.cancel();
            None
        }),
    };
    let enumerator = FakeDriveEnumerator::new(vec![drive_on(&device)]);

    let events = run(&image, &enumerator, &access, &token);

    assert_eq!(events.last(), Some(&FlashEvent::Cancelled));
    assert!(events.contains(&FlashEvent::PhaseStarted(FlashPhase::Writing)));
    assert!(!events.contains(&FlashEvent::PhaseStarted(FlashPhase::Finishing)));
    let written = fs::metadata(&device).unwrap().len() as usize;
    assert!(
        written > 0 && written < len,
        "stopped part way, wrote {written}"
    );
    assert_eq!(*calls.lock().unwrap(), ["unmount", "open"]);
}

#[test]
fn cancelling_before_the_drive_is_touched_leaves_it_alone() {
    let dir = temp_dir("cancel-early");
    let (image, _) = big_image(&dir);
    let device = dir.join("drive.img");
    fs::write(&device, vec![0x55; 4096]).unwrap();
    let token = CancelToken::new();
    token.cancel();
    let calls: Calls = Default::default();
    let access = ScriptedAccess {
        calls: calls.clone(),
        open: scripted_open(&device, 0, || None),
    };

    let events = run(
        &image,
        &FakeDriveEnumerator::new(vec![drive_on(&device)]),
        &access,
        &token,
    );

    assert_eq!(events.last(), Some(&FlashEvent::Cancelled));
    assert!(calls.lock().unwrap().is_empty());
    assert_eq!(fs::read(&device).unwrap(), vec![0x55; 4096]);
}

#[test]
fn cancelling_while_the_user_authorizes_does_not_write() {
    let dir = temp_dir("cancel-auth");
    let (image, _) = big_image(&dir);
    let device = dir.join("drive.img");
    fs::write(&device, vec![0x55; 4096]).unwrap();
    let token = CancelToken::new();
    let during_prompt = token.clone();
    let calls: Calls = Default::default();
    let path = device.clone();
    let access = ScriptedAccess {
        calls: calls.clone(),
        open: Box::new(move || {
            // The user pressed Cancel while the authorization prompt was up, then approved.
            during_prompt.cancel();
            Ok(Box::new(
                fs::OpenOptions::new()
                    .write(true)
                    .read(true)
                    .open(&path)
                    .unwrap(),
            ) as Box<dyn DriveTarget>)
        }),
    };

    let events = run(
        &image,
        &FakeDriveEnumerator::new(vec![drive_on(&device)]),
        &access,
        &token,
    );

    assert_eq!(events.last(), Some(&FlashEvent::Cancelled));
    assert!(!calls.lock().unwrap().contains(&"eject".to_string()));
    assert_eq!(fs::read(&device).unwrap(), vec![0x55; 4096]);
}

#[test]
fn a_denied_authorization_is_reported_as_such_and_nothing_is_written() {
    let dir = temp_dir("denied");
    let (image, _) = big_image(&dir);
    let device = dir.join("drive.img");
    fs::write(&device, vec![0x55; 4096]).unwrap();
    let calls: Calls = Default::default();
    let access = ScriptedAccess {
        calls: calls.clone(),
        open: Box::new(|| Err(AccessError::Denied)),
    };

    let events = run(
        &image,
        &FakeDriveEnumerator::new(vec![drive_on(&device)]),
        &access,
        &CancelToken::new(),
    );

    assert!(matches!(
        events.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::AccessDenied
    ));
    assert!(!calls.lock().unwrap().contains(&"eject".to_string()));
    assert_eq!(fs::read(&device).unwrap(), vec![0x55; 4096]);
}

#[test]
fn a_drive_unplugged_mid_flash_is_reported_as_removed() {
    let dir = temp_dir("removed");
    let (image, _) = big_image(&dir);
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();
    let enumerator = FakeDriveEnumerator::new(vec![drive_on(&device)]);
    let unplug = enumerator.clone();
    let calls: Calls = Default::default();
    let access = ScriptedAccess {
        calls: calls.clone(),
        open: scripted_open(&device, 1, move || {
            unplug.set(vec![]);
            Some(io::Error::from_raw_os_error(5))
        }),
    };

    let events = run(&image, &enumerator, &access, &CancelToken::new());

    assert!(matches!(
        events.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::DriveRemoved
    ));
    assert!(!calls.lock().unwrap().contains(&"eject".to_string()));
}

#[test]
fn a_write_error_on_a_connected_drive_is_a_write_failure() {
    let dir = temp_dir("write-error");
    let (image, _) = big_image(&dir);
    let device = dir.join("drive.img");
    fs::write(&device, b"").unwrap();
    let access = ScriptedAccess {
        calls: Default::default(),
        open: scripted_open(&device, 1, || Some(io::Error::from_raw_os_error(28))),
    };

    let events = run(
        &image,
        &FakeDriveEnumerator::new(vec![drive_on(&device)]),
        &access,
        &CancelToken::new(),
    );

    assert!(matches!(
        events.last(),
        Some(FlashEvent::Failed(e)) if e.kind == FlashErrorKind::WriteFailed
    ));
}
