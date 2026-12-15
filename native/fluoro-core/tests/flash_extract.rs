//! Seam A: an `Extract` Flash through the core's public API, onto a file-backed Drive, then
//! the Drive's contents read back: partition table, FAT32, files, `.swm` parts.

mod common;

use std::fs::{self, File};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use common::*;
use fluoro_core::wim::{Wim, WimCompression};
use fluoro_core::{
    run_flash_tuned, start_flash, CancelToken, Customization, Drive, FakeDriveEnumerator,
    FakeRegionalSettingsSource, FileDriveAccess, FlashErrorKind, FlashEvent, FlashOptions,
    FlashPhase, FlashRequest, FlashTuning, PartitionScheme, RegionalSettings,
    RegionalSettingsSource,
};

const DRIVE_BYTES: u64 = 64 * 1024 * 1024;
const PARTITION_START: u64 = 2048 * 512;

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

fn blank_drive(dir: &Path) -> PathBuf {
    let device = dir.join("drive.img");
    let file = File::create(&device).unwrap();
    file.set_len(DRIVE_BYTES).unwrap();
    device
}

fn flash_tuned(
    image: &Path,
    device: &Path,
    access: &FileDriveAccess,
    tuning: &FlashTuning,
    cancel: &CancelToken,
) -> Vec<FlashEvent> {
    flash_customized(
        image,
        device,
        access,
        tuning,
        cancel,
        Customization::default(),
    )
}

fn flash_customized(
    image: &Path,
    device: &Path,
    access: &FileDriveAccess,
    tuning: &FlashTuning,
    cancel: &CancelToken,
    customization: Customization,
) -> Vec<FlashEvent> {
    let mut events = Vec::new();
    run_flash_tuned(
        &FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: "stick".into(),
            verify: false,
            customization,
            options: Default::default(),
        },
        &FakeDriveEnumerator::new(vec![drive_on(device, DRIVE_BYTES)]),
        access,
        cancel,
        tuning,
        &mut |e| events.push(e),
    );
    events
}

fn flash(image: &Path, device: &Path, access: &FileDriveAccess) -> Vec<FlashEvent> {
    flash_tuned(
        image,
        device,
        access,
        &FlashTuning::default(),
        &CancelToken::new(),
    )
}

/// The partition 1 of the Drive as a FAT filesystem, read with an independent reader.
struct Slice {
    file: File,
    start: u64,
    len: u64,
    pos: u64,
}

impl Read for Slice {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min((self.len - self.pos) as usize);
        self.file.seek(SeekFrom::Start(self.start + self.pos))?;
        let r = self.file.read(&mut buf[..n])?;
        self.pos += r as u64;
        Ok(r)
    }
}

impl Write for Slice {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.file.seek(SeekFrom::Start(self.start + self.pos))?;
        let w = self.file.write(buf)?;
        self.pos += w as u64;
        Ok(w)
    }
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl Seek for Slice {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.pos = match from {
            SeekFrom::Start(n) => n,
            SeekFrom::End(d) => (self.len as i64 + d) as u64,
            SeekFrom::Current(d) => (self.pos as i64 + d) as u64,
        };
        Ok(self.pos)
    }
}

fn open_fat(device: &Path) -> fatfs::FileSystem<Slice> {
    let mbr = fs::read(device).unwrap()[..512].to_vec();
    let sectors = u32::from_le_bytes(mbr[446 + 12..446 + 16].try_into().unwrap()) as u64;
    open_fat_of(device, sectors)
}

fn open_fat_of(device: &Path, sectors: u64) -> fatfs::FileSystem<Slice> {
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(device)
        .unwrap();
    fatfs::FileSystem::new(
        Slice {
            file,
            start: PARTITION_START,
            len: sectors * 512,
            pos: 0,
        },
        fatfs::FsOptions::new(),
    )
    .expect("the partition holds a readable FAT filesystem")
}

fn read_fat(fs: &fatfs::FileSystem<Slice>, path: &str) -> Vec<u8> {
    let mut file = fs
        .root_dir()
        .open_file(path)
        .unwrap_or_else(|e| panic!("{path}: {e:?}"));
    let mut data = Vec::new();
    file.read_to_end(&mut data).unwrap();
    data
}

fn fat_names(fs: &fatfs::FileSystem<Slice>, dir: &str) -> Vec<String> {
    let root = fs.root_dir();
    let d = if dir.is_empty() {
        root
    } else {
        root.open_dir(dir).unwrap()
    };
    let mut names: Vec<String> = d
        .iter()
        .map(|e| e.unwrap().file_name())
        .filter(|n| n != "." && n != "..")
        .collect();
    names.sort();
    names
}

struct Fixture {
    install_wim: Vec<u8>,
    spec: ImageSpec,
}

fn windows_fixture(install_name: &'static str) -> Fixture {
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
            file("setup.exe", &noise(70_000, 2)),
            Node::Dir("boot", vec![file("bcd", &noise(3000, 3))]),
            Node::Dir(
                "efi",
                vec![Node::Dir(
                    "boot",
                    vec![file("bootx64.efi", &noise(20_000, 4))],
                )],
            ),
            Node::Dir(
                "sources",
                vec![
                    file("boot.wim", &noise(120_000, 5)),
                    Node::File {
                        name: install_name,
                        data: install_wim.clone(),
                        declared: None,
                    },
                ],
            ),
        ],
    };
    Fixture { install_wim, spec }
}

fn write_windows_image(dir: &Path, fixture: &Fixture) -> PathBuf {
    write_fixture(dir, "windows.iso", &build_image(&fixture.spec))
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

#[test]
fn a_windows_installer_becomes_an_mbr_drive_with_a_fat32_partition() {
    let dir = temp_dir("extract-mbr");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);
    let access = FileDriveAccess::new();

    let events = flash(&image, &device, &access);

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let bytes = fs::read(&device).unwrap();
    assert_eq!(&bytes[510..512], &[0x55, 0xAA], "MBR signature");
    let entry = &bytes[446..462];
    assert_eq!(entry[0], 0x80, "active");
    assert_eq!(entry[4], 0x0C, "FAT32 (LBA)");
    assert_eq!(u32::from_le_bytes(entry[8..12].try_into().unwrap()), 2048);
    assert_eq!(
        u32::from_le_bytes(entry[12..16].try_into().unwrap()) as u64,
        DRIVE_BYTES / 512 - 2048,
        "the partition spans the rest of the Drive"
    );
    assert!(
        bytes[462..510].iter().all(|b| *b == 0),
        "one partition only"
    );
    assert_eq!(access.calls(), ["unmount", "open", "eject"]);
}

#[test]
fn the_filesystem_is_fat32_with_the_image_label_and_a_hidden_sector_count() {
    let dir = temp_dir("extract-bpb");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);

    flash(&image, &device, &FileDriveAccess::new());

    let bytes = fs::read(&device).unwrap();
    let boot = &bytes[PARTITION_START as usize..PARTITION_START as usize + 512];
    assert_eq!(&boot[82..90], b"FAT32   ");
    assert_eq!(
        &boot[71..82],
        b"CCCOMA_X64F",
        "label of the Image, FAT length"
    );
    assert_eq!(u32::from_le_bytes(boot[28..32].try_into().unwrap()), 2048);
    let fs = open_fat(&device);
    assert_eq!(fs.volume_label(), "CCCOMA_X64F");
    assert_eq!(fs.fat_type(), fatfs::FatType::Fat32);
}

#[test]
fn every_file_of_the_image_is_on_the_drive_with_its_content() {
    let dir = temp_dir("extract-files");
    let fixture = windows_fixture("install.wim");
    let image = write_windows_image(&dir, &fixture);
    let device = blank_drive(&dir);

    flash(&image, &device, &FileDriveAccess::new());

    let fs = open_fat(&device);
    assert_eq!(read_fat(&fs, "bootmgr"), noise(5000, 1));
    assert_eq!(read_fat(&fs, "setup.exe"), noise(70_000, 2));
    assert_eq!(read_fat(&fs, "boot/bcd"), noise(3000, 3));
    assert_eq!(read_fat(&fs, "efi/boot/bootx64.efi"), noise(20_000, 4));
    assert_eq!(read_fat(&fs, "sources/boot.wim"), noise(120_000, 5));
    assert_eq!(read_fat(&fs, "sources/install.wim"), fixture.install_wim);
    assert_eq!(
        fat_names(&fs, ""),
        ["bootmgr", "boot", "efi", "setup.exe", "sources"]
            .iter()
            .map(|s| s.to_string())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
    );
}

#[test]
fn the_phases_of_an_extract_are_partitioning_formatting_copying_then_finishing() {
    let dir = temp_dir("extract-phases");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);

    let events = flash(&image, &device, &FileDriveAccess::new());

    assert_eq!(
        phases(&events),
        [
            FlashPhase::Preparing,
            FlashPhase::Partitioning,
            FlashPhase::Formatting,
            FlashPhase::Copying,
            FlashPhase::Finishing
        ]
    );
    let copying: Vec<(u64, u64)> = events
        .iter()
        .filter_map(|e| match e {
            FlashEvent::Progress {
                phase: FlashPhase::Copying,
                bytes_done,
                bytes_total,
                ..
            } => Some((*bytes_done, *bytes_total)),
            _ => None,
        })
        .collect();
    let (done, total) = *copying.last().unwrap();
    assert_eq!(done, total);
    assert!(
        total > 200_000,
        "the total counts the Image's files: {total}"
    );
}

#[test]
fn an_install_wim_over_the_fat32_limit_is_split_into_parts_that_fit() {
    let dir = temp_dir("extract-split");
    let fixture = windows_fixture("install.wim");
    let image = write_windows_image(&dir, &fixture);
    let device = blank_drive(&dir);
    // FAT32's 4 GB scaled down so the fixture WIM (about 310 KB) is "oversized".
    let tuning = FlashTuning {
        fat32_max_file_bytes: 200_000,
        wim_part_bytes: 150_000,
        ..FlashTuning::default()
    };

    let events = flash_tuned(
        &image,
        &device,
        &FileDriveAccess::new(),
        &tuning,
        &CancelToken::new(),
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    assert!(phases(&events).contains(&FlashPhase::Splitting));
    let fs = open_fat(&device);
    let sources = fat_names(&fs, "sources");
    assert!(!sources.contains(&"install.wim".to_string()), "{sources:?}");
    let swm: Vec<&String> = sources.iter().filter(|n| n.ends_with(".swm")).collect();
    assert!(swm.len() >= 3, "{sources:?}");
    assert!(sources.contains(&"install.swm".to_string()));
    assert!(sources.contains(&"install2.swm".to_string()));
    let mut parts = Vec::new();
    for name in &swm {
        let bytes = read_fat(&fs, &format!("sources/{name}"));
        assert!(bytes.len() <= 150_000, "{name}: {}", bytes.len());
        parts.push(parse_wim_part(&bytes));
    }
    let mut contents: Vec<Vec<u8>> = parts
        .iter()
        .flat_map(|p| p.blobs.iter().filter(|b| b.0 & 2 == 0).map(|b| b.2.clone()))
        .collect();
    contents.sort();
    let mut expected: Vec<Vec<u8>> = (0..5).map(|i| noise(60_000 + i * 1000, i as u8)).collect();
    expected.sort();
    assert_eq!(contents, expected, "the WIM's files are in the parts");
    assert_eq!(
        read_fat(&fs, "sources/boot.wim"),
        noise(120_000, 5),
        "the rest is copied"
    );
}

#[test]
fn progress_of_the_split_reaches_its_total() {
    let dir = temp_dir("extract-split-progress");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);
    let tuning = FlashTuning {
        fat32_max_file_bytes: 200_000,
        wim_part_bytes: 150_000,
        ..FlashTuning::default()
    };

    let events = flash_tuned(
        &image,
        &device,
        &FileDriveAccess::new(),
        &tuning,
        &CancelToken::new(),
    );

    let last = events
        .iter()
        .filter_map(|e| match e {
            FlashEvent::Progress {
                phase: FlashPhase::Splitting,
                bytes_done,
                bytes_total,
                ..
            } => Some((*bytes_done, *bytes_total)),
            _ => None,
        })
        .next_back()
        .expect("split progress");
    assert_eq!(last.0, last.1);
    assert!(last.1 > 300_000);
}

#[test]
fn another_file_over_the_fat32_limit_fails_before_the_drive_is_touched() {
    let dir = temp_dir("extract-big-file");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);
    let access = FileDriveAccess::new();
    // setup.exe (70 KB) is over the limit, and it is not the install image.
    let tuning = FlashTuning {
        fat32_max_file_bytes: 60_000,
        wim_part_bytes: 50_000,
        ..FlashTuning::default()
    };

    let events = flash_tuned(&image, &device, &access, &tuning, &CancelToken::new());

    match events.last() {
        Some(FlashEvent::Failed(e)) => assert_eq!(e.kind, FlashErrorKind::ImageUnreadable),
        other => panic!("{other:?}"),
    }
    assert!(access.calls().is_empty());
}

#[test]
fn a_drive_too_small_for_the_files_and_the_filesystem_is_refused() {
    let dir = temp_dir("extract-small");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = dir.join("tiny.img");
    File::create(&device)
        .unwrap()
        .set_len(8 * 1024 * 1024)
        .unwrap();
    let access = FileDriveAccess::new();
    let mut events = Vec::new();

    run_flash_tuned(
        &FlashRequest {
            image_path: image,
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        &FakeDriveEnumerator::new(vec![drive_on(&device, 8 * 1024 * 1024)]),
        &access,
        &CancelToken::new(),
        &FlashTuning::default(),
        &mut |e| events.push(e),
    );

    match events.last() {
        Some(FlashEvent::Failed(e)) => assert_eq!(e.kind, FlashErrorKind::DriveTooSmall),
        other => panic!("{other:?}"),
    }
    assert!(access.calls().is_empty());
}

#[test]
fn cancelling_during_the_copy_stops_with_a_cancelled_outcome() {
    let dir = temp_dir("extract-cancel");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    let handle = start_flash(
        FlashRequest {
            image_path: image,
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        Arc::new(FakeDriveEnumerator::new(vec![drive_on(
            &device,
            DRIVE_BYTES,
        )])),
        Arc::new(FileDriveAccess::new()),
        Box::new(move |e| sink.lock().unwrap().push(e)),
    );
    handle.cancel_token().cancel();
    handle.join();

    let events = events.lock().unwrap().clone();
    assert_eq!(events.last(), Some(&FlashEvent::Cancelled), "{events:?}");
}

#[test]
fn a_cancel_requested_while_copying_is_honoured_before_the_drive_is_ejected() {
    let dir = temp_dir("extract-cancel-copy");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);
    let access = FileDriveAccess::new();
    let cancel = CancelToken::new();
    let trigger = cancel.clone();
    let mut events = Vec::new();

    run_flash_tuned(
        &FlashRequest {
            image_path: image,
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options: Default::default(),
        },
        &FakeDriveEnumerator::new(vec![drive_on(&device, DRIVE_BYTES)]),
        &access,
        &cancel,
        &FlashTuning::default(),
        &mut |e| {
            if matches!(e, FlashEvent::PhaseStarted(FlashPhase::Copying)) {
                trigger.cancel();
            }
            events.push(e);
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Cancelled));
    assert_eq!(
        access.calls(),
        ["unmount", "open"],
        "no eject after a cancel"
    );
}

fn leak(name: String) -> &'static str {
    Box::leak(name.into_boxed_str())
}

#[test]
fn directories_with_many_long_names_span_several_clusters_and_keep_every_name() {
    let dir = temp_dir("extract-long-names");
    let long = |i: usize| leak(format!("Mixed Case File {i:03}.Txt"));
    let mut spec = windows_fixture("install.wim").spec;
    // 12 files in the root (about 40 entries: three 512-byte clusters) and 20 in a directory.
    spec.root
        .extend((0..12).map(|i| file(long(i), format!("root {i}").as_bytes())));
    spec.root.push(Node::Dir(
        "Support Files",
        (0..20)
            .map(|i| file(long(100 + i), format!("support {i}").as_bytes()))
            .collect(),
    ));
    let image = write_fixture(&dir, "windows.iso", &build_image(&spec));
    let device = blank_drive(&dir);

    let events = flash(&image, &device, &FileDriveAccess::new());

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let fs = open_fat(&device);
    for i in 0..12 {
        assert_eq!(read_fat(&fs, long(i)), format!("root {i}").as_bytes());
    }
    for i in 0..20 {
        let path = format!("Support Files/{}", long(100 + i));
        assert_eq!(read_fat(&fs, &path), format!("support {i}").as_bytes());
    }
    assert_eq!(fat_names(&fs, "Support Files").len(), 20);
}

// ---------------------------------------------------------------------------------------
// Customization: the answer file in the boot image
// ---------------------------------------------------------------------------------------

/// A real two-image boot WIM, like a Windows installer's `boot.wim` (PE, then Setup).
fn real_boot_wim(dir: &Path) -> Vec<u8> {
    let tree = dir.join("boot-tree");
    fs::create_dir_all(tree.join("sources")).unwrap();
    fs::write(tree.join("sources").join("setup.exe"), noise(30_000, 9)).unwrap();
    let mut wim = Wim::create(WimCompression::Lzx).unwrap();
    for name in ["Microsoft Windows PE", "Microsoft Windows Setup"] {
        let image = wim.add_empty_image(name).unwrap();
        wim.add_path(image, &tree, "\\").unwrap();
    }
    let path = dir.join("boot-source.wim");
    wim.write(&path).unwrap();

    fs::read(path).unwrap()
}

fn customizable_image(dir: &Path) -> (PathBuf, Vec<u8>) {
    let boot = real_boot_wim(dir);
    let mut fixture = windows_fixture("install.wim");
    for node in &mut fixture.spec.root {
        if let Node::Dir("sources", children) = node {
            for child in children.iter_mut() {
                if let Node::File {
                    name: "boot.wim",
                    data,
                    ..
                } = child
                {
                    *data = boot.clone();
                }
            }
        }
    }

    (write_windows_image(dir, &fixture), boot)
}

/// The `Autounattend.xml` at the root of every image of the boot WIM the Drive holds, `None`
/// when absent (WinPE reads it from there for the `windowsPE` pass).
fn autounattend_in_drive(dir: &Path, device: &Path) -> Vec<Option<String>> {
    let fs = open_fat(device);
    let copy = dir.join("boot-on-drive.wim");
    fs::write(&copy, read_fat(&fs, "sources/boot.wim")).unwrap();
    let wim = Wim::open(&copy, false).unwrap();

    (1..=wim.image_count().unwrap())
        .map(|image| {
            wim.read_file(image, "\\Autounattend.xml")
                .ok()
                .map(|bytes| String::from_utf8(bytes).unwrap())
        })
        .collect()
}

/// The answer file on the media, which Setup copies to `%WINDIR%\Panther\unattend.xml`.
fn media_answer_in_drive(device: &Path) -> Option<String> {
    let fs = open_fat(device);
    let mut file = fs
        .root_dir()
        .open_file("sources/$OEM$/$$/Panther/unattend.xml")
        .ok()?;
    let mut text = String::new();
    file.read_to_string(&mut text).unwrap();

    Some(text)
}

/// The answer file the Drive holds, wherever Setup will find it. Fails when there are two.
fn answer_in_drive(dir: &Path, device: &Path) -> String {
    let in_boot = autounattend_in_drive(dir, device).into_iter().flatten();
    let on_media = media_answer_in_drive(device);
    let mut all: Vec<String> = in_boot.chain(on_media).collect();
    // Both images of a boot WIM may carry the same file.
    all.dedup();
    assert_eq!(all.len(), 1, "exactly one answer file: {all:?}");

    all.remove(0)
}

fn flash_with(dir: &Path, customization: Customization) -> (PathBuf, Vec<FlashEvent>) {
    let (device, events, _) = flash_with_boot_image(dir, customization);

    (device, events)
}

/// [`flash_with`], also returning the boot image the Image started with.
fn flash_with_boot_image(
    dir: &Path,
    customization: Customization,
) -> (PathBuf, Vec<FlashEvent>, Vec<u8>) {
    let (image, boot) = customizable_image(dir);
    let device = blank_drive(dir);
    let events = flash_customized(
        &image,
        &device,
        &FileDriveAccess::new(),
        &FlashTuning::default(),
        &CancelToken::new(),
        customization,
    );

    (device, events, boot)
}

#[test]
fn the_boot_image_gets_an_answer_file_with_exactly_the_selected_options() {
    let dir = temp_dir("customize-both");
    let (device, events) = flash_with(
        &dir,
        Customization {
            remove_requirements: true,
            remove_online_account: true,
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let answers = autounattend_in_drive(&dir, &device);
    assert_eq!(answers.len(), 2, "both images of the boot WIM");
    assert_eq!(answers[0], None, "the plain WinPE image is left alone");
    assert_eq!(media_answer_in_drive(&device), None, "one place only");
    {
        let xml = answers[1]
            .clone()
            .expect("the Setup image has the answer file");
        for wanted in [
            "BypassTPMCheck",
            "BypassSecureBootCheck",
            "BypassRAMCheck",
            "BypassNRO",
            "HideOnlineAccountScreens",
        ] {
            assert!(xml.contains(wanted), "{wanted} in {xml}");
        }
    }
    // The rest of the boot image is what it was.
    let fs = open_fat(&device);
    assert_eq!(read_fat(&fs, "bootmgr"), noise(5000, 1));
}

#[test]
fn only_the_requirements_option_leaves_the_account_alone() {
    let dir = temp_dir("customize-requirements");
    let (device, events) = flash_with(
        &dir,
        Customization {
            remove_requirements: true,
            remove_online_account: false,
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let xml = answer_in_drive(&dir, &device);
    assert!(xml.contains("BypassTPMCheck"));
    assert!(!xml.contains("BypassNRO"));
    assert!(!xml.contains("HideOnlineAccountScreens"));
}

#[test]
fn only_the_account_option_leaves_the_requirements_alone() {
    let dir = temp_dir("customize-account");
    let (device, events, boot) = flash_with_boot_image(
        &dir,
        Customization {
            remove_requirements: false,
            remove_online_account: true,
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    // No windowsPE pass: the answer file is on the media and the boot image is left alone.
    let xml = media_answer_in_drive(&device).expect("answer file on the media");
    assert!(xml.contains("BypassNRO"));
    assert!(!xml.contains("LabConfig"));
    assert_eq!(autounattend_in_drive(&dir, &device), [None, None]);
    assert_eq!(read_fat(&open_fat(&device), "sources/boot.wim"), boot);
}

#[test]
fn a_stock_installer_gets_no_answer_file_and_its_boot_image_untouched() {
    let dir = temp_dir("customize-none");
    let (image, boot) = customizable_image(&dir);
    let device = blank_drive(&dir);

    let events = flash(&image, &device, &FileDriveAccess::new());

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    assert!(!phases(&events).contains(&FlashPhase::Customizing));
    assert_eq!(autounattend_in_drive(&dir, &device), [None, None]);
    assert_eq!(media_answer_in_drive(&device), None);
    assert_eq!(read_fat(&open_fat(&device), "sources/boot.wim"), boot);
}

#[test]
fn customizing_is_a_phase_before_the_drive_is_touched() {
    let dir = temp_dir("customize-phases");
    let (_, events) = flash_with(
        &dir,
        Customization {
            remove_requirements: true,
            remove_online_account: false,
            ..Default::default()
        },
    );

    assert_eq!(
        phases(&events),
        [
            FlashPhase::Preparing,
            FlashPhase::Customizing,
            FlashPhase::Partitioning,
            FlashPhase::Formatting,
            FlashPhase::Copying,
            FlashPhase::Finishing
        ]
    );
    let customizing: Vec<(u64, u64)> = events
        .iter()
        .filter_map(|e| match e {
            FlashEvent::Progress {
                phase: FlashPhase::Customizing,
                bytes_done,
                bytes_total,
                ..
            } => Some((*bytes_done, *bytes_total)),
            _ => None,
        })
        .collect();
    let (done, total) = *customizing.last().unwrap();
    assert_eq!((done, total > 0), (total, true));
}

#[test]
fn a_boot_image_that_cannot_be_customized_fails_before_the_drive_is_touched() {
    let dir = temp_dir("customize-broken");
    // The default fixture's boot.wim is noise, not a WIM.
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);
    let access = FileDriveAccess::new();

    let events = flash_customized(
        &image,
        &device,
        &access,
        &FlashTuning::default(),
        &CancelToken::new(),
        Customization {
            remove_requirements: true,
            remove_online_account: true,
            ..Default::default()
        },
    );

    match events.last() {
        Some(FlashEvent::Failed(error)) => {
            assert_eq!(error.kind, FlashErrorKind::CustomizationFailed, "{error}")
        }
        other => panic!("{other:?}"),
    }
    assert!(
        fs::read(&device).unwrap().iter().all(|b| *b == 0),
        "the Drive was not written"
    );
    assert!(access.calls().is_empty(), "nothing was unmounted or opened");
}

#[test]
fn the_customization_is_not_applied_to_a_raw_flash() {
    let dir = temp_dir("customize-raw");
    let image = write_fixture(&dir, "linux.iso", &linux_hybrid_iso());
    let device = blank_drive(&dir);

    let events = flash_customized(
        &image,
        &device,
        &FileDriveAccess::new(),
        &FlashTuning::default(),
        &CancelToken::new(),
        Customization {
            remove_requirements: true,
            remove_online_account: true,
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    assert!(!phases(&events).contains(&FlashPhase::Customizing));
    let written = fs::read(&device).unwrap();
    let image_bytes = fs::read(&image).unwrap();
    assert_eq!(&written[..image_bytes.len()], image_bytes.as_slice());
}

#[test]
fn a_local_account_is_created_with_an_empty_password_in_the_media_answer_file() {
    let dir = temp_dir("customize-local-account");
    let (device, events) = flash_with(
        &dir,
        Customization {
            local_account_name: Some("Ada".into()),
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let xml = media_answer_in_drive(&device).expect("answer file on the media");
    assert!(xml.contains("<Name>Ada</Name>"), "{xml}");
    assert!(xml.contains("<Group>Administrators;Power Users</Group>"));
    assert!(xml.contains("/logonpasswordchg:yes"));
    // Empty password: Fluoro never handles one.
    assert!(xml.contains("<Value>UABhAHMAcwB3AG8AcgBkAA==</Value>"));
    assert!(!xml.contains("LabConfig"));
    assert_eq!(autounattend_in_drive(&dir, &device), [None, None]);
}

#[test]
fn skipping_the_privacy_questions_is_in_the_answer_file() {
    let dir = temp_dir("customize-privacy");
    let (device, events) = flash_with(
        &dir,
        Customization {
            skip_privacy_questions: true,
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let xml = answer_in_drive(&dir, &device);
    assert!(xml.contains("<ProtectYourPC>3</ProtectYourPC>"), "{xml}");
    assert!(!xml.contains("PreventDeviceEncryption"));
}

#[test]
fn disabling_bitlocker_is_in_the_answer_file() {
    let dir = temp_dir("customize-bitlocker");
    let (device, events) = flash_with(
        &dir,
        Customization {
            disable_bitlocker: true,
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let xml = answer_in_drive(&dir, &device);
    assert!(xml.contains("PreventDeviceEncryption"), "{xml}");
    assert!(!xml.contains("ProtectYourPC"));
}

#[test]
fn an_invalid_account_name_fails_before_the_drive_is_touched() {
    let dir = temp_dir("customize-bad-account");
    let (image, _) = customizable_image(&dir);
    let device = blank_drive(&dir);
    let access = FileDriveAccess::new();

    let events = flash_customized(
        &image,
        &device,
        &access,
        &FlashTuning::default(),
        &CancelToken::new(),
        Customization {
            local_account_name: Some("Ada/Lovelace".into()),
            ..Default::default()
        },
    );

    match events.last() {
        Some(FlashEvent::Failed(error)) => {
            assert_eq!(error.kind, FlashErrorKind::CustomizationFailed, "{error}")
        }
        other => panic!("{other:?}"),
    }
    assert!(
        fs::read(&device).unwrap().iter().all(|b| *b == 0),
        "the Drive was not written"
    );
    assert!(access.calls().is_empty(), "nothing was unmounted or opened");
}

/// What the current Windows user's settings look like once read: the fake source stands in for
/// the Windows one.
fn current_user_regional_settings() -> RegionalSettings {
    FakeRegionalSettingsSource(Ok(RegionalSettings {
        language: "it-IT".into(),
        input_locale: "0410:00000410".into(),
        time_zone: "W. Europe Standard Time".into(),
    }))
    .current()
    .unwrap()
}

#[test]
fn the_regional_settings_of_the_user_are_in_the_answer_file() {
    let dir = temp_dir("customize-regional");
    let (device, events) = flash_with(
        &dir,
        Customization {
            regional_settings: Some(current_user_regional_settings()),
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let xml = answer_in_drive(&dir, &device);
    assert!(
        xml.contains("<InputLocale>0410:00000410</InputLocale>"),
        "{xml}"
    );
    assert!(xml.contains("<SystemLocale>it-IT</SystemLocale>"));
    assert!(xml.contains("<UserLocale>it-IT</UserLocale>"));
    assert!(xml.contains("<TimeZone>W. Europe Standard Time</TimeZone>"));
    assert!(!xml.contains("LabConfig"));
}

#[test]
fn regional_settings_without_the_option_leave_no_trace() {
    let dir = temp_dir("customize-no-regional");
    let (device, events) = flash_with(
        &dir,
        Customization {
            remove_requirements: true,
            ..Default::default()
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let xml = answer_in_drive(&dir, &device);
    for absent in ["InputLocale", "UserLocale", "TimeZone"] {
        assert!(!xml.contains(absent), "{absent}");
    }
}

#[test]
fn regional_settings_that_are_not_windows_identifiers_fail_before_the_drive_is_touched() {
    let dir = temp_dir("customize-bad-regional");
    let (image, _) = customizable_image(&dir);
    let device = blank_drive(&dir);
    let access = FileDriveAccess::new();
    let mut settings = current_user_regional_settings();
    settings.language = "it-IT</UserLocale>".into();

    let events = flash_customized(
        &image,
        &device,
        &access,
        &FlashTuning::default(),
        &CancelToken::new(),
        Customization {
            regional_settings: Some(settings),
            ..Default::default()
        },
    );

    match events.last() {
        Some(FlashEvent::Failed(error)) => {
            assert_eq!(error.kind, FlashErrorKind::CustomizationFailed, "{error}")
        }
        other => panic!("{other:?}"),
    }
    assert!(fs::read(&device).unwrap().iter().all(|b| *b == 0));
    assert!(access.calls().is_empty());
}

// ---------------------------------------------------------------------------------------
// An oversized install.esd: converted to a WIM in the scratch directory, then split
// ---------------------------------------------------------------------------------------

const ESD_IMAGES: u8 = 3;
const ESD_FILE_BYTES: usize = 80_000;
/// FAT32's 4 GB scaled down so the fixture ESD (about 250 KB) is "oversized".
const ESD_FAT32_LIMIT: u64 = 200_000;

/// A solid (LZMS) ESD of three images, each with its own `file.bin`.
fn solid_esd(dir: &Path) -> Vec<u8> {
    let mut wim = Wim::create(WimCompression::Lzms).unwrap();
    for n in 1..=ESD_IMAGES {
        let tree = dir.join(format!("esd-tree{n}"));
        fs::create_dir_all(&tree).unwrap();
        fs::write(tree.join("file.bin"), noise(ESD_FILE_BYTES, 100 + n)).unwrap();
        let image = wim.add_empty_image(&format!("Windows {n}")).unwrap();
        wim.add_path(image, &tree, "\\").unwrap();
    }
    let path = dir.join("install-source.esd");
    wim.write_solid(&path).unwrap();
    let bytes = fs::read(path).unwrap();
    assert!(bytes.len() as u64 > ESD_FAT32_LIMIT, "{}", bytes.len());

    bytes
}

/// A Windows installer Image whose `install.esd` is `esd` and whose `boot.wim` is `boot`.
fn esd_image(dir: &Path, esd: &[u8], boot: Vec<u8>) -> PathBuf {
    let mut fixture = windows_fixture("install.esd");
    for node in &mut fixture.spec.root {
        if let Node::Dir("sources", children) = node {
            for child in children.iter_mut() {
                if let Node::File { name, data, .. } = child {
                    match *name {
                        "install.esd" => *data = esd.to_vec(),
                        "boot.wim" => *data = boot.clone(),
                        _ => {}
                    }
                }
            }
        }
    }

    write_windows_image(dir, &fixture)
}

fn esd_tuning(scratch: &Path) -> FlashTuning {
    FlashTuning {
        fat32_max_file_bytes: ESD_FAT32_LIMIT,
        wim_part_bytes: 150_000,
        scratch_dir: Some(scratch.to_path_buf()),
        scratch_free_bytes: None,
        ..FlashTuning::default()
    }
}

fn scratch_entries(scratch: &Path) -> Vec<String> {
    fs::read_dir(scratch)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

struct EsdFlash {
    device: PathBuf,
    scratch: PathBuf,
    access: FileDriveAccess,
    events: Vec<FlashEvent>,
}

/// An ESD Image, its blank Drive and an empty scratch directory.
struct EsdSetup {
    image: PathBuf,
    device: PathBuf,
    scratch: PathBuf,
    /// The size of the `install.esd` inside the Image.
    esd_bytes: u64,
    /// The size of the `boot.wim` inside the Image.
    boot_bytes: u64,
    customization: Customization,
}

fn esd_setup(tag: &str, customization: Customization) -> EsdSetup {
    let dir = temp_dir(tag);
    let scratch = dir.join("scratch");
    fs::create_dir_all(&scratch).unwrap();
    let esd = solid_esd(&dir);
    let boot = if customization.is_empty() {
        noise(120_000, 5)
    } else {
        real_boot_wim(&dir)
    };
    let boot_bytes = boot.len() as u64;
    let image = esd_image(&dir, &esd, boot);
    let device = blank_drive(&dir);

    EsdSetup {
        image,
        device,
        scratch,
        esd_bytes: esd.len() as u64,
        boot_bytes,
        customization,
    }
}

fn run_esd(setup: &EsdSetup, tune: impl FnOnce(&mut FlashTuning)) -> EsdFlash {
    let access = FileDriveAccess::new();
    let mut tuning = esd_tuning(&setup.scratch);
    tune(&mut tuning);
    let events = flash_customized(
        &setup.image,
        &setup.device,
        &access,
        &tuning,
        &CancelToken::new(),
        setup.customization.clone(),
    );

    EsdFlash {
        device: setup.device.clone(),
        scratch: setup.scratch.clone(),
        access,
        events,
    }
}

fn flash_esd(
    tag: &str,
    tune: impl FnOnce(&mut FlashTuning),
    customization: Customization,
) -> EsdFlash {
    run_esd(&esd_setup(tag, customization), tune)
}

fn failure(events: &[FlashEvent]) -> FlashErrorKind {
    match events.last() {
        Some(FlashEvent::Failed(e)) => e.kind,
        other => panic!("{other:?}"),
    }
}

#[test]
fn an_oversized_solid_esd_ends_as_valid_swm_parts_and_no_temporary_file_is_left() {
    let flash = flash_esd("extract-esd", |_| {}, Customization::default());

    assert_eq!(
        flash.events.last(),
        Some(&FlashEvent::Succeeded),
        "{:?}",
        flash.events
    );
    let fs_on_drive = open_fat(&flash.device);
    let sources = fat_names(&fs_on_drive, "sources");
    assert!(!sources.iter().any(|n| n.ends_with(".esd")), "{sources:?}");
    assert!(!sources.contains(&"install.wim".to_string()), "{sources:?}");
    let parts: Vec<String> = sources
        .iter()
        .filter(|n| n.ends_with(".swm"))
        .cloned()
        .collect();
    assert!(parts.len() >= 2, "{sources:?}");
    assert!(parts.contains(&"install.swm".to_string()));

    // The parts are a WIM that wimlib reads back: every image, every file.
    let check = flash.scratch.parent().unwrap().join("parts-on-drive");
    fs::create_dir_all(&check).unwrap();
    let mut on_disk = Vec::new();
    for name in &parts {
        let bytes = read_fat(&fs_on_drive, &format!("sources/{name}"));
        assert!(bytes.len() <= 150_000, "{name}: {}", bytes.len());
        let path = check.join(name);
        fs::write(&path, bytes).unwrap();
        on_disk.push(path);
    }
    let mut wim = Wim::open(&check.join("install.swm"), false).unwrap();
    let references: Vec<&Path> = on_disk.iter().map(PathBuf::as_path).collect();
    wim.reference_parts(&references).unwrap();
    assert_eq!(wim.image_count().unwrap(), ESD_IMAGES as u32);
    for n in 1..=ESD_IMAGES {
        assert_eq!(
            wim.read_file(n as u32, "\\file.bin").unwrap(),
            noise(ESD_FILE_BYTES, 100 + n),
            "image {n}"
        );
    }
    assert_eq!(
        read_fat(&fs_on_drive, "sources/boot.wim"),
        noise(120_000, 5),
        "the rest is copied"
    );
    assert_eq!(scratch_entries(&flash.scratch), Vec::<String>::new());
}

#[test]
fn converting_is_its_own_phase_with_progress_before_the_drive_is_touched() {
    let flash = flash_esd("extract-esd-phase", |_| {}, Customization::default());

    let phases = phases(&flash.events);
    let position = |phase| phases.iter().position(|p| *p == phase).unwrap();
    assert!(position(FlashPhase::Preparing) < position(FlashPhase::Converting));
    assert!(position(FlashPhase::Converting) < position(FlashPhase::Partitioning));
    assert!(position(FlashPhase::Partitioning) < position(FlashPhase::Splitting));
    let progress: Vec<(u64, u64)> = flash
        .events
        .iter()
        .filter_map(|e| match e {
            FlashEvent::Progress {
                phase: FlashPhase::Converting,
                bytes_done,
                bytes_total,
                ..
            } => Some((*bytes_done, *bytes_total)),
            _ => None,
        })
        .collect();
    assert!(progress.len() >= 3, "{progress:?}");
    assert!(
        progress.windows(2).all(|w| w[0].0 <= w[1].0),
        "{progress:?}"
    );
    assert_eq!(progress.first().map(|p| p.0), Some(0));
    assert!(
        progress.iter().any(|p| p.0 > 0 && p.0 < p.1),
        "{progress:?}"
    );
    let last = progress.last().unwrap();
    assert_eq!(last.0, last.1);
}

#[test]
fn too_little_temporary_space_fails_before_anything_is_written_to_the_drive() {
    let flash = flash_esd(
        "extract-esd-space",
        |t| t.scratch_free_bytes = Some(1_000_000),
        Customization::default(),
    );

    assert_eq!(
        failure(&flash.events),
        FlashErrorKind::NotEnoughTemporarySpace
    );
    assert!(!phases(&flash.events).contains(&FlashPhase::Converting));
    assert_eq!(
        fs::read(&flash.device).unwrap(),
        vec![0; DRIVE_BYTES as usize]
    );
    assert!(flash.access.calls().is_empty());
    assert_eq!(scratch_entries(&flash.scratch), Vec::<String>::new());
}

#[test]
fn the_temporary_space_needed_is_what_the_plan_says() {
    let setup = esd_setup("extract-esd-space-exact", Customization::default());
    let needed = fluoro_core::convert_esd_scratch_bytes(setup.esd_bytes);

    let short = run_esd(&setup, |t| t.scratch_free_bytes = Some(needed - 1));
    assert_eq!(
        failure(&short.events),
        FlashErrorKind::NotEnoughTemporarySpace
    );
    let enough = run_esd(&setup, |t| t.scratch_free_bytes = Some(needed));

    assert_eq!(
        enough.events.last(),
        Some(&FlashEvent::Succeeded),
        "{:?}",
        enough.events
    );
}

#[test]
fn the_customized_boot_image_is_counted_in_the_temporary_space() {
    let both = Customization {
        remove_requirements: true,
        ..Default::default()
    };
    let setup = esd_setup("extract-esd-space-boot", both);
    let needed = fluoro_core::convert_esd_scratch_bytes(setup.esd_bytes) + setup.boot_bytes;

    let short = run_esd(&setup, |t| t.scratch_free_bytes = Some(needed - 1));
    assert_eq!(
        failure(&short.events),
        FlashErrorKind::NotEnoughTemporarySpace
    );
    assert!(short.access.calls().is_empty());
    let enough = run_esd(&setup, |t| t.scratch_free_bytes = Some(needed));

    assert_eq!(
        enough.events.last(),
        Some(&FlashEvent::Succeeded),
        "{:?}",
        enough.events
    );
    let phases = phases(&enough.events);
    assert!(
        phases.iter().position(|p| *p == FlashPhase::Customizing)
            < phases.iter().position(|p| *p == FlashPhase::Converting)
    );
    assert_eq!(scratch_entries(&enough.scratch), Vec::<String>::new());
}

#[test]
fn an_esd_wimlib_cannot_read_fails_before_the_drive_is_touched_and_cleans_up() {
    let dir = temp_dir("extract-esd-broken");
    let scratch = dir.join("scratch");
    fs::create_dir_all(&scratch).unwrap();
    let image = esd_image(&dir, &noise(300_000, 9), noise(120_000, 5));
    let device = blank_drive(&dir);
    let access = FileDriveAccess::new();

    let events = flash_tuned(
        &image,
        &device,
        &access,
        &esd_tuning(&scratch),
        &CancelToken::new(),
    );

    assert_eq!(failure(&events), FlashErrorKind::ConversionFailed);
    assert!(phases(&events).contains(&FlashPhase::Converting));
    assert_eq!(fs::read(&device).unwrap(), vec![0; DRIVE_BYTES as usize]);
    assert!(access.calls().is_empty());
    assert_eq!(scratch_entries(&scratch), Vec::<String>::new());
}

#[test]
fn cancelling_the_conversion_leaves_the_drive_alone_and_cleans_up() {
    let dir = temp_dir("extract-esd-cancel");
    let scratch = dir.join("scratch");
    fs::create_dir_all(&scratch).unwrap();
    let image = esd_image(&dir, &solid_esd(&dir), noise(120_000, 5));
    let device = blank_drive(&dir);
    let access = FileDriveAccess::new();
    let cancel = CancelToken::new();
    let mut events = Vec::new();

    run_flash_tuned(
        &FlashRequest {
            image_path: image,
            drive_id: "stick".into(),
            verify: false,
            customization: Customization::default(),
            options: Default::default(),
        },
        &FakeDriveEnumerator::new(vec![drive_on(&device, DRIVE_BYTES)]),
        &access,
        &cancel,
        &esd_tuning(&scratch),
        &mut |e| {
            // Cancel as soon as the conversion has started copying.
            if matches!(e, FlashEvent::PhaseStarted(FlashPhase::Converting)) {
                cancel.cancel();
            }
            events.push(e);
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Cancelled), "{events:?}");
    assert!(!phases(&events).contains(&FlashPhase::Partitioning));
    assert_eq!(fs::read(&device).unwrap(), vec![0; DRIVE_BYTES as usize]);
    assert!(access.calls().is_empty());
    assert_eq!(scratch_entries(&scratch), Vec::<String>::new());
}

// ---- Advanced options: GPT, label, BIOS boot records ----

fn flash_with_options(image: &Path, device: &Path, options: FlashOptions) -> Vec<FlashEvent> {
    let mut events = Vec::new();
    run_flash_tuned(
        &FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: "stick".into(),
            verify: false,
            customization: Default::default(),
            options,
        },
        &FakeDriveEnumerator::new(vec![drive_on(device, DRIVE_BYTES)]),
        &FileDriveAccess::new(),
        &CancelToken::new(),
        &FlashTuning::default(),
        &mut |e| events.push(e),
    );
    events
}

/// The CRC-32 GPT uses, written out independently of the core.
fn gpt_crc(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, slot) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 == 1 {
                0xEDB8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
        *slot = c;
    }
    !data.iter().fold(!0u32, |c, b| {
        table[((c ^ *b as u32) & 0xFF) as usize] ^ (c >> 8)
    })
}

fn u32_at(b: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(b[at..at + 4].try_into().unwrap())
}

fn u64_at(b: &[u8], at: usize) -> u64 {
    u64::from_le_bytes(b[at..at + 8].try_into().unwrap())
}

/// A GPT header read and checked: its own CRC, the entries' CRC, where it says things are.
struct GptHeader {
    own_lba: u64,
    backup_lba: u64,
    first_usable: u64,
    last_usable: u64,
    disk_guid: [u8; 16],
    entries_lba: u64,
}

fn read_gpt_header(disk: &[u8], lba: u64) -> GptHeader {
    let at = (lba * 512) as usize;
    let mut header = disk[at..at + 92].to_vec();
    assert_eq!(&header[0..8], b"EFI PART", "signature at LBA {lba}");
    assert_eq!(u32_at(&header, 8), 0x0001_0000, "revision");
    assert_eq!(u32_at(&header, 12), 92, "header size");
    let crc = u32_at(&header, 16);
    header[16..20].fill(0);
    assert_eq!(gpt_crc(&header), crc, "header CRC at LBA {lba}");
    assert_eq!(u32_at(&header, 80), 128, "entry count");
    assert_eq!(u32_at(&header, 84), 128, "entry size");
    let parsed = GptHeader {
        own_lba: u64_at(&header, 24),
        backup_lba: u64_at(&header, 32),
        first_usable: u64_at(&header, 40),
        last_usable: u64_at(&header, 48),
        disk_guid: header[56..72].try_into().unwrap(),
        entries_lba: u64_at(&header, 72),
    };
    assert_eq!(parsed.own_lba, lba);
    let entries_at = (parsed.entries_lba * 512) as usize;
    assert_eq!(
        gpt_crc(&disk[entries_at..entries_at + 128 * 128]),
        u32_at(&header, 88),
        "entries CRC at LBA {lba}"
    );
    parsed
}

#[test]
fn a_gpt_drive_has_a_protective_mbr_two_valid_headers_and_one_fat32_partition() {
    let dir = temp_dir("extract-gpt");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);

    let events = flash_with_options(
        &image,
        &device,
        FlashOptions {
            partition_scheme: PartitionScheme::Gpt,
            volume_label: None,
        },
    );

    assert_eq!(events.last(), Some(&FlashEvent::Succeeded), "{events:?}");
    let disk = fs::read(&device).unwrap();
    let last_lba = DRIVE_BYTES / 512 - 1;
    // Protective MBR: one 0xEE partition from LBA 1, no boot code.
    assert_eq!(&disk[510..512], &[0x55, 0xAA]);
    assert!(
        disk[..440].iter().all(|b| *b == 0),
        "UEFI only: no BIOS boot code"
    );
    assert_eq!(disk[446], 0x00, "not active");
    assert_eq!(disk[446 + 4], 0xEE);
    assert_eq!(u32_at(&disk, 446 + 8), 1);
    assert_eq!(u32_at(&disk, 446 + 12) as u64, last_lba);
    assert!(
        disk[462..510].iter().all(|b| *b == 0),
        "one protective entry only"
    );
    // Both headers valid and pointing at each other.
    let primary = read_gpt_header(&disk, 1);
    let backup = read_gpt_header(&disk, last_lba);
    assert_eq!((primary.backup_lba, backup.backup_lba), (last_lba, 1));
    assert_eq!(primary.disk_guid, backup.disk_guid);
    assert_eq!(primary.entries_lba, 2);
    assert_eq!(backup.entries_lba, last_lba - 32);
    assert_eq!(
        (primary.first_usable, primary.last_usable),
        (34, last_lba - 33)
    );
    assert_eq!(
        disk[(primary.entries_lba * 512) as usize..][..128 * 128],
        disk[(backup.entries_lba * 512) as usize..][..128 * 128],
        "the backup entries copy the primary ones"
    );
    // One basic data partition from LBA 2048 to the last usable sector, then nothing.
    let entry = &disk[1024..1024 + 128];
    assert_eq!(
        entry[0..16],
        [
            0xA2, 0xA0, 0xD0, 0xEB, 0xE5, 0xB9, 0x33, 0x44, 0x87, 0xC0, 0x68, 0xB6, 0xB7, 0x26,
            0x99, 0xC7
        ],
        "Microsoft basic data"
    );
    assert!(entry[16..32].iter().any(|b| *b != 0), "unique GUID set");
    assert_ne!(
        entry[16..32],
        primary.disk_guid,
        "unique GUID differs from the disk's"
    );
    assert_eq!(u64_at(entry, 32), 2048);
    assert_eq!(u64_at(entry, 40), primary.last_usable);
    assert!(
        disk[1024 + 128..1024 + 128 * 128].iter().all(|b| *b == 0),
        "one entry only"
    );
    // The filesystem is where the partition says, with every file.
    let fs = open_fat_of(&device, primary.last_usable - 2048 + 1);
    assert_eq!(
        fat_names(&fs, ""),
        ["boot", "bootmgr", "efi", "setup.exe", "sources"]
    );
    assert_eq!(read_fat(&fs, "efi/boot/bootx64.efi"), noise(20_000, 4));
}

#[test]
fn the_label_option_replaces_the_images_label() {
    let dir = temp_dir("extract-label");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);

    flash_with_options(
        &image,
        &device,
        FlashOptions {
            partition_scheme: PartitionScheme::Mbr,
            volume_label: Some("my stick".into()),
        },
    );

    let bytes = fs::read(&device).unwrap();
    let boot = &bytes[PARTITION_START as usize..PARTITION_START as usize + 512];
    assert_eq!(&boot[71..82], b"MY STICK   ", "BPB label");
    let fs = open_fat(&device);
    assert_eq!(
        fs.volume_label(),
        "MY STICK",
        "label entry in the root directory"
    );
}

#[test]
fn an_mbr_drive_carries_the_windows_boot_code_for_bios() {
    let dir = temp_dir("extract-bios");
    let image = write_windows_image(&dir, &windows_fixture("install.wim"));
    let device = blank_drive(&dir);

    flash(&image, &device, &FileDriveAccess::new());

    let disk = fs::read(&device).unwrap();
    // The Windows 7 MBR: starts with `xor ax,ax; mov ss,ax; mov sp,0x7c00`, is followed by the
    // disk signature and the table, and carries the English messages in its first 440 bytes.
    assert_eq!(&disk[..7], &[0x33, 0xC0, 0x8E, 0xD0, 0xBC, 0x00, 0x7C]);
    let text = String::from_utf8_lossy(&disk[..440]);
    assert!(text.contains("Invalid partition table"), "{text:?}");
    assert!(text.contains("Missing operating system"), "{text:?}");
    assert_eq!(&disk[510..512], &[0x55, 0xAA]);
    assert_eq!(disk[446], 0x80, "the boot code boots the active partition");
    // The FAT32 boot record: jump, the volume's own BPB, the code, the stages that look up
    // `bootmgr`, and the partition's hidden sector count the code addresses the disk with.
    let at = PARTITION_START as usize;
    let sector = |n: usize| &disk[at + n * 512..at + (n + 1) * 512];
    assert_eq!(&sector(0)[..3], &[0xEB, 0x58, 0x90]);
    assert_eq!(&sector(0)[82..90], b"FAT32   ");
    assert_eq!(
        &sector(0)[90..94],
        &[0x33, 0xC9, 0x8E, 0xD1],
        "code after the BPB"
    );
    assert!(
        sector(0).windows(11).any(|w| w == b"BOOTMGR    "),
        "the name it looks up"
    );
    assert_eq!(&sector(0)[510..512], &[0x55, 0xAA]);
    assert_eq!(
        &sector(1)[0..4],
        b"RRaA",
        "FSInfo untouched by the boot code"
    );
    assert_eq!(&sector(1)[510..512], &[0x55, 0xAA]);
    assert_eq!(&sector(2)[0..4], &[0xFA, 0x66, 0x0F, 0xB6], "second stage");
    assert_eq!(
        &sector(2)[510..512],
        &[0x55, 0xAA],
        "second stage ends with the boot signature"
    );
    assert_eq!(
        &sector(12)[0..5],
        &[0x66, 0x0F, 0xB6, 0x46, 0x10],
        "third stage"
    );
    assert_eq!(
        u32_at(sector(0), 28),
        2048,
        "hidden sectors = partition start"
    );
    // And the filesystem is still the one the files were copied onto.
    let fs = open_fat(&device);
    assert_eq!(read_fat(&fs, "bootmgr"), noise(5000, 1));
}
