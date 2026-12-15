//! Seam C: a Drive produced by a real Flash boots in a virtual machine.
//!
//! Slow and opt-in: every test here is `#[ignore]`d, so `cargo test` never runs them. Run the
//! suite with one command (see `native/tests/vm_boot/README.md` for prerequisites):
//!
//! ```text
//! FLUORO_TEST_LINUX_IMAGE=/path/to/distro.iso \
//!   cargo test -p fluoro-core --test vm_boot -- --ignored --nocapture
//! ```
//!
//! Each test flashes the Image onto a file-backed Drive with the production Flash engine,
//! attaches that file to QEMU as a USB disk and boots it with OVMF (UEFI) or SeaBIOS (legacy
//! BIOS). "Booted" is judged without OCR: the same VM is first booted from an *empty* Drive
//! (the control), which shows only what the firmware itself paints. The flashed Drive has booted
//! once its screen settles on something the control never showed (the bootloader's menu, the
//! kernel, the live environment), or once the serial console carries a bootloader or kernel
//! marker. The last frame is saved as a PNG for a human to look at.
//!
//! The Windows tests (ticket 13) flash a real Windows installer Image with the requirements
//! Customization and boot it in a VM without TPM; see [`SetupDriver`] for how "Setup
//! started and did not stop on the hardware check" is decided.

#![cfg(unix)]

mod common;

use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

use fluoro_core::{
    start_flash, Customization, Drive, FakeDriveEnumerator, FileDriveAccess, FlashEvent,
    FlashOptions, FlashRequest, PartitionScheme,
};

/// Path of the Linux hybrid Image to boot. The suite skips when it is unset or missing.
const IMAGE_ENV: &str = "FLUORO_TEST_LINUX_IMAGE";
/// Seconds to wait for the flashed Drive to reach its boot menu (default 240).
const TIMEOUT_ENV: &str = "FLUORO_VM_TIMEOUT_SECS";
/// Directory that receives the screenshots and serial logs (default: a temp directory).
const OUT_ENV: &str = "FLUORO_VM_OUT_DIR";
/// Path of the Windows installer Image for the Windows tests. They skip when it is unset or missing.
const WINDOWS_IMAGE_ENV: &str = "FLUORO_TEST_WINDOWS_IMAGE";
/// Set (to anything) to also run the control test: the same Image Flashed *without* the
/// Customization must stop on the requirements check. Needs a Windows 11 Image.
const WINDOWS_CONTROL_ENV: &str = "FLUORO_TEST_WINDOWS_STOCK_CONTROL";
/// Seconds to wait for Windows Setup (default 900: Windows PE boots slowly, much more without KVM).
const WINDOWS_TIMEOUT_ENV: &str = "FLUORO_VM_WINDOWS_TIMEOUT_SECS";
/// Megabytes of RAM of the Windows VM (default 4096: the RAM check must not be what fails).
const WINDOWS_MEMORY_ENV: &str = "FLUORO_VM_WINDOWS_MEMORY_MB";
/// `none` (default) or `gtk`: with `gtk` QEMU opens a window so the run can be watched live.
const DISPLAY_ENV: &str = "FLUORO_VM_DISPLAY";
/// Directory holding the Tesseract `*.traineddata` files (default: `TESSDATA_PREFIX`, then Tesseract's own).
const TESSDATA_ENV: &str = "FLUORO_TESSDATA";
/// Tesseract languages joined with `+` (default `eng`); an Italian Image needs `eng+ita`.
const OCR_LANGS_ENV: &str = "FLUORO_OCR_LANGS";
/// Set (to `1`) to run the full unattended installation tests (ticket 13, extension): hours of
/// wall-clock and ~20 GB of disk, so never part of anything by default.
const FULL_INSTALL_ENV: &str = "FLUORO_TEST_WINDOWS_FULL_INSTALL";
/// Seconds to wait for an installation to reach the desktop (default 3600).
const INSTALL_TIMEOUT_ENV: &str = "FLUORO_VM_INSTALL_TIMEOUT_SECS";
/// Overrides for the OVMF code and variable-store images.
const OVMF_CODE_ENV: &str = "FLUORO_OVMF_CODE";
const OVMF_VARS_ENV: &str = "FLUORO_OVMF_VARS";

/// Substrings that only a bootloader or a kernel prints on the serial console.
const SERIAL_MARKERS: &[&str] = &[
    "Linux version",
    "Booting the kernel",
    "Loading /boot/vmlinuz",
    "ISOLINUX",
    "SYSLINUX",
    "GNU GRUB",
    "Welcome to ",
    "login:",
    BOOTMGR_STUB_MARKER,
];

/// What the stub `bootmgr` of the synthetic Windows Drive writes to the serial port.
const BOOTMGR_STUB_MARKER: &str = "FLUORO-BOOTMGR-STUB";

/// Share of pixels that must differ for two frames to count as different screens.
const DIFFERENT_PIXELS: f64 = 0.001;
/// How long the empty-Drive control is observed.
const CONTROL_SECS: u64 = 30;
const SAMPLE_EVERY: Duration = Duration::from_secs(1);

/// A number from the environment, or `default` when it is unset or not a number.
fn env_num<T: std::str::FromStr>(name: &str, default: T) -> T {
    std::env::var(name)
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

#[derive(Clone, Copy, PartialEq)]
enum Firmware {
    Uefi,
    Bios,
}

impl Firmware {
    fn name(self) -> &'static str {
        match self {
            Firmware::Uefi => "uefi",
            Firmware::Bios => "bios",
        }
    }
}

#[test]
#[ignore = "seam C: needs QEMU, OVMF and a real Linux Image (see native/tests/vm_boot/README.md)"]
fn a_flashed_linux_image_boots_under_uefi() {
    boots(Firmware::Uefi);
}

#[test]
#[ignore = "seam C: needs QEMU, SeaBIOS and a real Linux Image (see native/tests/vm_boot/README.md)"]
fn a_flashed_linux_image_boots_under_legacy_bios() {
    boots(Firmware::Bios);
}

/// 16-bit real mode code: what the Windows boot record jumps to (`2000:0000`, drive number in
/// `DL`). It writes the marker to COM1 and halts, so reaching it is observable without a real
/// Windows Image.
fn stub_bootmgr() -> Vec<u8> {
    let mut code = vec![
        0x0E, // push cs
        0x1F, // pop ds
        0xFC, // cld
        0xBE, 0x20, 0x00, // mov si, 0x20 (the message)
        0xBA, 0xF8, 0x03, // mov dx, 0x3f8 (COM1)
        0xAC, // lodsb
        0x84, 0xC0, // test al, al
        0x74, 0x03, // jz done
        0xEE, // out dx, al
        0xEB, 0xF8, // jmp lodsb
        0xF4, // done: hlt
        0xEB, 0xFD, // jmp done
    ];
    code.resize(0x20, 0x90);
    code.extend_from_slice(BOOTMGR_STUB_MARKER.as_bytes());
    code.extend_from_slice(b"\r\n\0");
    // More than a cluster, like the real file: the boot record follows its cluster chain.
    code.resize(6000, 0);
    code
}

/// A Windows installer Image whose `bootmgr` is the stub, Flashed with `options` onto a file.
fn flash_synthetic_windows(out: &Path, options: FlashOptions) -> PathBuf {
    use common::{build_image, file, ImageSpec, Node};

    let spec = ImageSpec {
        label: "STUB_WINDOWS",
        udf: true,
        hybrid: false,
        root: vec![
            file("bootmgr", &stub_bootmgr()),
            Node::Dir(
                "sources",
                vec![
                    file("boot.wim", &[7u8; 4096]),
                    file("install.wim", &[9u8; 4096]),
                ],
            ),
        ],
    };
    let image = common::write_fixture(out, "windows.iso", &build_image(&spec));
    let drive = out.join("windows-drive.img");
    flash_onto_file(
        &image,
        &drive,
        64 << 20,
        false,
        Customization::default(),
        options,
    );

    drive
}

fn boots_the_stub(name: &str, options: FlashOptions, limit: Duration) -> bool {
    // A directory of its own: the tests run in parallel.
    let out = out_dir_named(&format!("bios-windows-{name}"));
    let setup = Setup::discover(Firmware::Bios, &out);
    let drive = flash_synthetic_windows(&out, options);
    let run = run_vm(&setup, &drive, "windows", limit, |sample| {
        sample.serial_marker == Some(BOOTMGR_STUB_MARKER)
    });
    eprintln!(
        "[bios] serial log: {}",
        out.join("windows.serial.log").display()
    );

    run.reached
}

#[test]
#[ignore = "seam C: needs QEMU and SeaBIOS (see native/tests/vm_boot/README.md)"]
fn an_mbr_windows_drive_hands_over_to_bootmgr_under_legacy_bios() {
    assert!(
        boots_the_stub("mbr", FlashOptions::default(), Duration::from_secs(60)),
        "SeaBIOS never reached the stub bootmgr: the MBR code or the FAT32 boot record did not run"
    );
}

#[test]
#[ignore = "seam C: needs QEMU and SeaBIOS (see native/tests/vm_boot/README.md)"]
fn a_gpt_windows_drive_does_not_boot_under_legacy_bios() {
    let options = FlashOptions {
        partition_scheme: PartitionScheme::Gpt,
        volume_label: None,
    };

    assert!(
        !boots_the_stub("gpt", options, Duration::from_secs(25)),
        "GPT is UEFI only: a BIOS must not reach bootmgr"
    );
}

// ---------------------------------------------------------------- Windows Setup (ticket 13)

#[test]
#[ignore = "seam C: needs QEMU, OVMF, tesseract and a real Windows Image (see native/tests/vm_boot/README.md)"]
fn windows_setup_proceeds_past_the_hardware_check_under_uefi() {
    windows_setup(
        Firmware::Uefi,
        requirements_customization(),
        Expect::PastCheck,
    );
}

#[test]
#[ignore = "seam C: needs QEMU, SeaBIOS, tesseract and a real Windows Image (see native/tests/vm_boot/README.md)"]
fn windows_setup_proceeds_past_the_hardware_check_under_legacy_bios() {
    windows_setup(
        Firmware::Bios,
        requirements_customization(),
        Expect::PastCheck,
    );
}

/// The control: without the Customization a Windows 11 Image must stop on the check, proving the
/// verdict above can tell the two apart. Opt-in on top of the suite (`FLUORO_TEST_WINDOWS_STOCK_CONTROL`)
/// and meaningless for a Windows 10 Image, which has no such check.
#[test]
#[ignore = "seam C: needs QEMU, OVMF, tesseract and a real Windows 11 Image (see native/tests/vm_boot/README.md)"]
fn a_stock_windows_11_image_stops_on_the_hardware_check_under_uefi() {
    if std::env::var_os(WINDOWS_CONTROL_ENV).is_none() {
        eprintln!("SKIPPED: set {WINDOWS_CONTROL_ENV} to run the stock-installer control");
        return;
    }
    windows_setup(
        Firmware::Uefi,
        Customization::default(),
        Expect::BlockedByCheck,
    );
}

fn requirements_customization() -> Customization {
    Customization {
        remove_requirements: true,
        remove_online_account: true,
        ..Default::default()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Expect {
    PastCheck,
    BlockedByCheck,
}

fn windows_setup(firmware: Firmware, customization: Customization, expect: Expect) {
    let Some(image) = env_image(WINDOWS_IMAGE_ENV, "a Windows installer Image (.iso)") else {
        return;
    };
    require_tool(
        "tesseract",
        "apt install tesseract-ocr",
        "the Windows verdict reads Setup's screen (see native/tests/vm_boot/README.md)",
    );
    let tag = if expect == Expect::PastCheck {
        "windows"
    } else {
        "windows-stock"
    };
    let WindowsRun {
        out,
        setup,
        flashed,
        drive_size,
    } = WindowsRun::prepare(&image, firmware, tag, customization);
    let timeout = Duration::from_secs(env_num(WINDOWS_TIMEOUT_ENV, 900));
    let control = control_boot(&setup, drive_size);

    eprintln!(
        "[{}] booting the flashed Drive ({:?}), up to {}s",
        firmware.name(),
        expect,
        timeout.as_secs()
    );
    let mut driver = SetupDriver::new(&out, &control.frames);
    let boot = run_vm(&setup, &flashed, "flashed", timeout, |sample| {
        driver.step(sample, expect)
    });
    if let Some(last) = boot.frames.last() {
        let png = out.join(format!("{}-last-frame.png", firmware.name()));
        fs::write(&png, last.to_png()).unwrap();
        eprintln!("[{}] last frame: {}", firmware.name(), png.display());
    }
    eprintln!("[{}] screens seen: {}", firmware.name(), driver.log());

    assert!(
        !driver.blocked_early,
        "{}: Windows Setup stopped on the hardware requirements check despite the Customization \
         (screenshot: {})",
        firmware.name(),
        out.join(format!("step-{:02}-Blocked.png", driver.steps))
            .display()
    );
    assert!(
        driver.watch.left_firmware,
        "{}: the flashed Drive never left the firmware's own screens within {}s \
         (screenshots and logs in {})",
        firmware.name(),
        timeout.as_secs(),
        out.display()
    );
    assert!(
        driver.setup_reached,
        "{}: Windows Setup never showed up within {}s; last screen: {:?} \
         (screenshots and logs in {})",
        firmware.name(),
        timeout.as_secs(),
        driver.last_screen,
        out.display()
    );
    match expect {
        Expect::PastCheck => assert!(
            boot.reached,
            "{}: Setup started but did not get past the hardware requirements check within {}s \
             (last screen: {:?}; screenshots in {})",
            firmware.name(),
            timeout.as_secs(),
            driver.last_screen,
            out.display()
        ),
        Expect::BlockedByCheck => assert!(
            boot.reached,
            "{}: the stock installer was expected to stop on the hardware check but did not within \
             {}s (last screen: {:?}; is it a Windows 11 Image?)",
            firmware.name(),
            timeout.as_secs(),
            driver.last_screen
        ),
    }
    eprintln!(
        "[{}] Setup reached, verdict {:?} after {:.0}s",
        firmware.name(),
        expect,
        boot.elapsed.as_secs_f64()
    );
}

// ---------------------------------------------------------------- full installation (ticket 13)

/// The name of the local account the full installation creates.
const INSTALL_ACCOUNT: &str = "fluorotest";

#[test]
#[ignore = "seam C: hours; needs QEMU, OVMF, tesseract, libguestfs and a real Windows Image (see native/tests/vm_boot/README.md)"]
fn a_customized_windows_install_completes_unattended_under_uefi() {
    windows_full_install(Firmware::Uefi);
}

#[test]
#[ignore = "seam C: hours; needs QEMU, SeaBIOS, tesseract, libguestfs and a real Windows Image (see native/tests/vm_boot/README.md)"]
fn a_customized_windows_install_completes_unattended_under_legacy_bios() {
    windows_full_install(Firmware::Bios);
}

/// The Customization of the full installation: everything the core can ask Setup for, with the
/// regional settings of someone in California so they differ from any Image's own language.
fn full_customization() -> Customization {
    Customization {
        remove_requirements: true,
        remove_online_account: true,
        skip_privacy_questions: true,
        disable_bitlocker: true,
        local_account_name: Some(INSTALL_ACCOUNT.into()),
        regional_settings: Some(fluoro_core::RegionalSettings {
            language: "en-US".into(),
            input_locale: "0409:00000409".into(),
            time_zone: "Pacific Standard Time".into(),
        }),
    }
}

fn windows_full_install(firmware: Firmware) {
    let Some(image) = env_image(WINDOWS_IMAGE_ENV, "a Windows installer Image (.iso)") else {
        return;
    };
    if std::env::var(FULL_INSTALL_ENV).as_deref() != Ok("1") {
        eprintln!("SKIPPED: set {FULL_INSTALL_ENV}=1 to run the full unattended installation");
        return;
    }
    require_tool(
        "tesseract",
        "apt install tesseract-ocr",
        "the installation is read from the screen",
    );
    require_tool(
        "guestfish",
        "apt install libguestfs-tools",
        "the target disk is inspected offline",
    );
    let WindowsRun {
        out,
        mut setup,
        flashed,
        drive_size,
    } = WindowsRun::prepare(&image, firmware, "windows-install", full_customization());
    setup.cpus = 4;
    // The control is the same VM, without what only an installation needs.
    let control_setup = setup.clone();
    setup.allow_reboot = true;
    setup.graceful_shutdown = Some(Duration::from_secs(240));
    let timeout = Duration::from_secs(env_num(INSTALL_TIMEOUT_ENV, 3600));
    // The target is sparse: only what Windows writes takes room (about 15 GB).
    let target = out.join("target-disk.img");
    File::create(&target).unwrap().set_len(64 << 30).unwrap();
    setup.target_disk = Some(target.clone());
    let control = control_boot(&control_setup, drive_size);

    eprintln!(
        "[{}] installing unattended onto a 64 GB disk, up to {}s",
        firmware.name(),
        timeout.as_secs()
    );
    let mut driver = InstallDriver::new(&out, &control.frames);
    let boot = run_vm(&setup, &flashed, "flashed", timeout, |sample| {
        driver.step(sample)
    });
    if let Some(last) = boot.frames.last() {
        fs::write(out.join("last-frame.png"), last.to_png()).unwrap();
    }
    eprintln!(
        "[{}] pages seen ({}): {}",
        firmware.name(),
        driver.pages.len(),
        out.display()
    );
    assert!(
        driver.watch.left_firmware,
        "the flashed Drive never left the firmware's own screens (see {})",
        out.display()
    );
    assert!(
        boot.reached,
        "{}: the installation did not reach the desktop within {}s (last page: {:?}; pages in {})",
        firmware.name(),
        timeout.as_secs(),
        driver.watch.last_text.lines().take(6).collect::<Vec<_>>(),
        out.display()
    );
    eprintln!(
        "[{}] desktop reached after {:.0} min",
        firmware.name(),
        boot.elapsed.as_secs_f64() / 60.0
    );

    // What Setup showed: no network or Microsoft-account page at any point. Best effort: a frame
    // is read with OCR at most every 4 s and only when the picture changed, so a page that
    // flashes by can be missed. The registry assertions below are the authoritative ones.
    for page in &driver.pages {
        let text = normalise(page);
        for forbidden in OOBE_ACCOUNT_PAGES {
            assert!(
                !text.contains(forbidden),
                "{}: Setup showed a page asking for a network or an account ({forbidden:?}): {page}",
                firmware.name()
            );
        }
    }

    // Setup's own shutdown must have been clean, or the hives below may be dirty.
    assert!(
        boot.shut_down,
        "{}: Windows did not shut down cleanly after the ACPI power-off within 240 s; the \
         registry hives may be dirty (QEMU log: {})",
        firmware.name(),
        out.join("flashed.qemu.log").display()
    );

    // What it did, read from the disk with Windows shut down.
    let installed = InstalledWindows::open(&target, &out);
    installed.assert_customization(&full_customization());

    // Inspected and fine: the disks (about 20 GB) are not needed any more. Screenshots, logs and
    // the copied hives stay.
    for disk in [&target, &flashed, &out.join("empty-drive.img")] {
        let _ = fs::remove_file(disk);
    }
}

/// Fails unless `tool` runs.
fn require_tool(tool: &str, hint: &str, why: &str) {
    assert!(
        Command::new(tool)
            .arg("--version")
            .output()
            .is_ok_and(|o| o.status.success()),
        "{tool} is not on the PATH ({hint}): {why}"
    );
}

/// What the Windows tests share: the output directory, the VM, and the Drive the Image was
/// Flashed onto.
struct WindowsRun {
    out: PathBuf,
    setup: Setup,
    flashed: PathBuf,
    drive_size: u64,
}

impl WindowsRun {
    fn prepare(image: &Path, firmware: Firmware, tag: &str, customization: Customization) -> Self {
        let out = out_dir_named(&format!("{tag}-{}", firmware.name()));
        let mut setup = Setup::discover(firmware, &out);
        setup.memory_mb = env_num(WINDOWS_MEMORY_ENV, 4096);
        // Room for the whole Image plus the filesystem's own overhead; the file is sparse.
        let drive_size =
            (fs::metadata(image).unwrap().len() + (256 << 20)).next_multiple_of(1 << 20);
        let flashed = out.join("flashed-drive.img");
        flash_onto_file(
            image,
            &flashed,
            drive_size,
            false,
            customization,
            FlashOptions::default(),
        );

        Self {
            out,
            setup,
            flashed,
            drive_size,
        }
    }
}

/// Boots an empty Drive of `drive_size` for [`CONTROL_SECS`]: everything the firmware paints on
/// its own.
fn control_boot(setup: &Setup, drive_size: u64) -> Run {
    let empty = setup.out.join("empty-drive.img");
    File::create(&empty).unwrap().set_len(drive_size).unwrap();
    eprintln!(
        "[{}] control: booting an empty Drive for {CONTROL_SECS}s",
        setup.firmware.name()
    );
    let control = run_vm(
        setup,
        &empty,
        "control",
        Duration::from_secs(CONTROL_SECS),
        |_| false,
    );
    assert!(
        !control.frames.is_empty(),
        "the control VM never produced a screenshot (QEMU log: {})",
        setup.out.join("control.qemu.log").display()
    );

    control
}

/// Words of the OOBE pages a Customization must have made unnecessary, in English and Italian.
const OOBE_ACCOUNT_PAGES: &[&str] = &[
    "let's connect you to a network",
    "connettiamoti a una rete",
    "collegarti a una rete",
    "sign in with microsoft",
    "microsoft account",
    "account microsoft",
    "add your microsoft account",
];

/// Lower case, one space between words, curly quotes straightened.
fn normalise(text: &str) -> String {
    text.to_lowercase()
        .replace(['\u{2019}', '\u{2018}', '`'], "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// What both drivers share: the screen is compared with the empty-Drive control, read with
/// Tesseract only when it moved, and the keys of the page on screen are typed when it sits
/// unchanged.
struct Watcher<'a> {
    out: &'a Path,
    control: &'a [Frame],
    left_firmware: bool,
    novel_streak: u32,
    last_ocr: Option<Frame>,
    last_ocr_at: Instant,
    last_change: Instant,
    last_key: Instant,
    last_text: String,
    previous_text: String,
    key_set: Option<&'static [&'static str]>,
    next_key: usize,
}

impl<'a> Watcher<'a> {
    fn new(out: &'a Path, control: &'a [Frame]) -> Self {
        Self {
            out,
            control,
            left_firmware: false,
            novel_streak: 0,
            last_ocr: None,
            last_ocr_at: Instant::now(),
            last_change: Instant::now(),
            last_key: Instant::now(),
            last_text: String::new(),
            previous_text: String::new(),
            key_set: None,
            next_key: 0,
        }
    }

    /// Whether the screen has left the firmware's own: two consecutive frames unlike anything the
    /// control showed.
    fn left_firmware(&mut self, sample: &Sample) -> bool {
        let novel =
            sample.frame.has_content() && !self.control.iter().any(|f| f.same_screen(sample.frame));
        self.novel_streak = if novel { self.novel_streak + 1 } else { 0 };
        self.left_firmware |= self.novel_streak >= 2;

        self.left_firmware
    }

    /// Reads the frame with OCR if the picture moved (a spinner changes few pixels, a new page
    /// many) and the last reading is at least `gap` old (a progress bar moves all the time).
    fn read(&mut self, sample: &Sample, gap: Duration) -> Option<String> {
        let moved = !self
            .last_ocr
            .as_ref()
            .is_some_and(|f| f.same_screen(sample.frame));
        if moved {
            self.last_change = Instant::now();
        }
        if !moved || (self.last_ocr.is_some() && self.last_ocr_at.elapsed() < gap) {
            return None;
        }
        self.last_ocr = Some(sample.frame.clone());
        self.last_ocr_at = Instant::now();
        let text = ocr(sample.frame, self.out);
        let keys = keys_for(&text);
        if self.key_set != Some(keys) {
            self.key_set = Some(keys);
            self.next_key = 0;
        }
        self.previous_text = std::mem::replace(&mut self.last_text, text.clone());

        Some(text)
    }

    /// Whether the last reading is another page than the one before it.
    fn is_new_page(&self) -> bool {
        !same_page(&self.previous_text, &self.last_text)
    }

    /// Types the next key of the page's set once the same page sat unchanged for [`KEY_EVERY`].
    /// While nothing is recognised (`blind`) a space bar press answers a possible "Press any key
    /// to boot" prompt and is harmless anywhere else.
    fn keep_moving(&mut self, sample: &Sample, blind: bool) {
        if self.last_key.elapsed() < KEY_EVERY || self.last_change.elapsed() < KEY_EVERY {
            return;
        }
        self.last_key = Instant::now();
        if blind {
            sample.send_key("spc");
        } else {
            let keys = keys_for(&self.last_text);
            sample.send_key(keys[self.next_key % keys.len()]);
            self.next_key += 1;
        }
    }
}

/// Drives a full unattended installation: the same keys as [`SetupDriver`] while Setup asks
/// questions, then nothing (the Customization answers the rest) until the desktop shows.
struct InstallDriver<'a> {
    watch: Watcher<'a>,
    pages: Vec<String>,
    /// The disk page was shown, so Setup is past its questions.
    disk_page_seen: bool,
    /// Readings that were neither the disk page nor empty since it was last shown.
    readings_after_disk: u32,
    /// Setup has started installing: a post-disk page it names, the first reboot, or two
    /// readings in a row that are not the disk page any more.
    committed: bool,
    usb_ejected: bool,
}

impl<'a> InstallDriver<'a> {
    fn new(out: &'a Path, control: &'a [Frame]) -> Self {
        Self {
            watch: Watcher::new(out, control),
            pages: Vec::new(),
            disk_page_seen: false,
            readings_after_disk: 0,
            committed: false,
            usb_ejected: false,
        }
    }

    fn step(&mut self, sample: &Sample) -> bool {
        if !self.watch.left_firmware(sample) {
            return false;
        }

        if let Some(text) = self.watch.read(sample, Duration::from_secs(4)) {
            let lower = normalise(&text);
            if self.watch.is_new_page() && !lower.is_empty() {
                let png = self
                    .watch
                    .out
                    .join(format!("step-{:03}.png", self.pages.len() + 1));
                let _ = fs::write(&png, sample.frame.to_png());
                eprintln!(
                    "  page {}: {} ({})",
                    self.pages.len() + 1,
                    lower.chars().take(90).collect::<String>(),
                    png.display()
                );
                self.pages.push(text);
            }
            if is_disk_page(&lower) {
                self.disk_page_seen = true;
                self.readings_after_disk = 0;
            } else if self.disk_page_seen && !lower.is_empty() {
                self.readings_after_disk += 1;
                self.committed |= is_installing_page(&lower)
                    || is_rebooted_into_media(&lower)
                    || self.readings_after_disk >= 2;
            }
            if self.committed && !self.usb_ejected && is_rebooted_into_media(&lower) {
                // The first reboot of the installation: the firmware (or Setup, once it booted the
                // media again) is looking at the USB Drive. Take it away; the installed Windows
                // boots.
                self.usb_ejected = true;
                sample.eject_usb_drive_and_reset();
                self.watch.last_change = Instant::now();
            } else if self.usb_ejected {
                // Only the installed Windows can show a desktop: Setup's own pages never count.
                // The taskbar is read apart, the full frame of a desktop is mostly wallpaper.
                // Read at the frame's own size first: the taskbar's 9 pt "Search" box reads at 1x
                // and is lost at 2x, where Setup's text needs the bigger frame.
                let bar = sample.frame.bottom(60);
                let taskbar = |doubled| normalise(&ocr_scaled(&bar, self.watch.out, doubled));
                if is_desktop(&lower) || is_taskbar(&taskbar(false)) || is_taskbar(&taskbar(true)) {
                    return true;
                }
            }
        }

        // Questions Setup asks before it starts copying: answer them. After that, hands off.
        if !self.committed {
            self.watch.keep_moving(sample, self.pages.is_empty());
        }
        false
    }
}

/// "Where do you want to install Windows?".
fn is_disk_page(lower: &str) -> bool {
    [
        "where do you want to install",
        "select location to install",
        "dove vuoi installare",
        "percorso di installazione",
    ]
    .iter()
    .any(|n| lower.contains(n))
}

/// What shows once the guest rebooted during the installation and booted the media again: the
/// firmware's boot messages, or Setup's "you started an upgrade and booted from the media".
fn is_rebooted_into_media(lower: &str) -> bool {
    [
        "bdsdxe",
        "booted from the installation media",
        // Italian "Hai avviato un aggiornamento ed eseguito l'avvio dal supporto di
        // installazione". Tesseract garbles the first words ("hai iato"), so only the stable stem.
        "un aggiornamento",
    ]
    .iter()
    .any(|n| lower.contains(n))
}

/// A page Setup shows only while it copies and installs, after the disk page.
fn is_installing_page(lower: &str) -> bool {
    [
        "installing windows",
        "getting files ready",
        "installazione in corso",
        "installazione di windows in corso",
        "installazione di windows 11 in corso",
        "preparazione dei file",
    ]
    .iter()
    .any(|n| lower.contains(n))
}

/// The desktop of the installed Windows: the Recycle Bin icon's label.
fn is_desktop(lower: &str) -> bool {
    ["recycle bin", "cestino"].iter().any(|n| lower.contains(n))
}

/// The taskbar of the installed Windows, read apart from the rest of the screen (the wallpaper
/// under the icons often defeats OCR, the taskbar does not): its search box.
fn is_taskbar(lower: &str) -> bool {
    // Whole words: "ricerca", "cercando" or "research" are not the search box.
    lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "search" || w == "cerca")
}

/// The installed Windows on the target disk, opened read-only with libguestfs (no root).
struct InstalledWindows {
    hives: PathBuf,
}

/// Runs `guestfish --ro -a disk` with `script` on its standard input.
fn guestfish(disk: &Path, script: &str) -> std::process::Output {
    let mut child = Command::new("guestfish")
        .args(["--ro", "-a"])
        .arg(disk)
        .env("LIBGUESTFS_BACKEND", "direct")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to start guestfish");
    child
        .stdin
        .take()
        .unwrap()
        .write_all(script.as_bytes())
        .unwrap();

    child.wait_with_output().unwrap()
}

impl InstalledWindows {
    /// Copies the registry hives and the answer file out of the disk. libguestfs' own operating
    /// system detection does not know every Windows build, so the NTFS file system that holds
    /// `\Windows\System32\config\SYSTEM` is found by hand.
    fn open(disk: &Path, out: &Path) -> Self {
        let listing = guestfish(disk, "run\nlist-filesystems\n");
        let listing = String::from_utf8_lossy(&listing.stdout).into_owned();
        let system = "/Windows/System32/config/SYSTEM";
        let device = listing
            .lines()
            .filter_map(|l| l.strip_suffix(": ntfs"))
            .find(|device| {
                let probe = guestfish(
                    disk,
                    &format!("run\nmount-ro {device} /\nis-file {system}\n"),
                );
                String::from_utf8_lossy(&probe.stdout).trim() == "true"
            })
            .unwrap_or_else(|| {
                panic!("no NTFS file system of the target disk holds a Windows ({listing:?})")
            });

        let hives = out.join("hives");
        fs::create_dir_all(&hives).unwrap();
        let mut script = format!("run\nmount-ro {device} /\n");
        for (guest, local) in [
            ("/Windows/System32/config/SAM", "SAM"),
            ("/Windows/System32/config/SYSTEM", "SYSTEM"),
            ("/Windows/System32/config/SOFTWARE", "SOFTWARE"),
            ("/Windows/Panther/unattend.xml", "unattend.xml"),
            (
                format!("/Users/{INSTALL_ACCOUNT}/NTUSER.DAT").as_str(),
                "ACCOUNT_USER",
            ),
        ] {
            script.push_str(&format!(
                "download {guest} {}\n",
                hives.join(local).display()
            ));
        }
        let result = guestfish(disk, &script);
        assert!(
            result.status.success(),
            "guestfish could not copy the hives off the target disk: {}",
            String::from_utf8_lossy(&result.stderr)
        );

        Self { hives }
    }

    /// `hivexregedit --export` of `key` in `hive`, as text. `--unsafe`: Windows keeps recent
    /// changes in the hive's transaction logs until it next loads it, and shutting down does not
    /// always fold them in.
    fn export(&self, hive: &str, key: &str) -> String {
        let file = self.hives.join(hive);
        assert!(file.is_file(), "{hive} was not found on the target disk");
        let out = Command::new("hivexregedit")
            .args(["--unsafe", "--export"])
            .arg(&file)
            .arg(key)
            .output()
            .expect("hivexregedit is not on the PATH (apt install libhivex-bin)");
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn assert_customization(&self, c: &Customization) {
        let regional = c.regional_settings.as_ref().unwrap();
        let account = c.local_account_name.as_deref().unwrap();

        // The local account is in the SAM.
        let names = self.export("SAM", "\\SAM\\Domains\\Account\\Users\\Names");
        assert!(
            names
                .to_lowercase()
                .contains(&format!("\\names\\{}]", account.to_lowercase())),
            "the local account {account:?} is not in the SAM: {names}"
        );

        // The answer file reached the installation, and the options Setup keeps under OOBE.
        let unattend = fs::read_to_string(self.hives.join("unattend.xml")).unwrap_or_default();
        assert!(
            unattend.contains(account) && unattend.contains("<ProtectYourPC>3</ProtectYourPC>"),
            "Panther\\unattend.xml is not the Customization's answer file: {unattend}"
        );
        let oobe = self.export("SOFTWARE", "\\Microsoft\\Windows\\CurrentVersion\\OOBE");
        for (name, expected) in [
            ("BypassNRO", 1),
            ("HideOnlineAccountScreens", 1),
            ("HideWirelessSetupInOOBE", 1),
            ("HideLocalAccountScreen", 1),
            // 3: do not ask the privacy questions.
            ("ProtectYourPC", 3),
        ] {
            assert_eq!(
                reg_dword(&oobe, name),
                Some(expected),
                "OOBE {name} is not {expected}: {oobe}"
            );
        }

        // Regional settings: the time zone, the system locale, and what the new account got
        // (formats and keyboard), the way Windows stores them.
        let tz = self.export("SYSTEM", "\\ControlSet001\\Control\\TimeZoneInformation");
        assert_eq!(
            reg_string(&tz, "TimeZoneKeyName").as_deref(),
            Some(regional.time_zone.as_str()),
            "time zone: {tz}"
        );
        let nls = self.export("SYSTEM", "\\ControlSet001\\Control\\Nls\\Language");
        assert_eq!(
            reg_string(&nls, "Default").as_deref(),
            Some("0409"),
            "system locale (en-US is 0409): {nls}"
        );
        let international = self.export("ACCOUNT_USER", "\\Control Panel\\International");
        assert_eq!(
            reg_string(&international, "LocaleName").as_deref(),
            Some(regional.language.as_str()),
            "the account's formats: {international}"
        );
        let keyboard = self.export("ACCOUNT_USER", "\\Keyboard Layout\\Preload");
        assert_eq!(
            reg_string(&keyboard, "1").as_deref(),
            Some("00000409"),
            "the account's first keyboard (US): {keyboard}"
        );

        // BitLocker's automatic device encryption is switched off.
        let bitlocker = self.export("SYSTEM", "\\ControlSet001\\Control\\BitLocker");
        assert_eq!(
            reg_dword(&bitlocker, "PreventDeviceEncryption"),
            Some(1),
            "device encryption is not prevented: {bitlocker}"
        );
    }
}

/// The lines of the key's own values in a `hivexregedit --export`: after its `[header]` and up
/// to the first subkey's header.
fn own_values(export: &str) -> impl Iterator<Item = &str> {
    export
        .lines()
        .skip_while(|l| !l.starts_with('['))
        .skip(1)
        .take_while(|l| !l.starts_with('['))
}

/// The REG_SZ value `name` of the key of a `hivexregedit --export` (not its subkeys'): the
/// export writes strings as `hex(1):` UTF-16LE bytes.
fn reg_string(export: &str, name: &str) -> Option<String> {
    let line = own_values(export).find(|l| l.starts_with(&format!("\"{name}\"=hex(1):")))?;
    let bytes: Vec<u8> = line
        .split_once("hex(1):")?
        .1
        .split(',')
        .filter_map(|b| u8::from_str_radix(b.trim(), 16).ok())
        .collect();
    let units: Vec<u16> = bytes
        .as_chunks::<2>()
        .0
        .iter()
        .map(|&c| u16::from_le_bytes(c))
        .take_while(|&u| u != 0)
        .collect();

    Some(String::from_utf16_lossy(&units))
}

/// The REG_DWORD value `name` of the key of a `hivexregedit --export` (not its subkeys').
fn reg_dword(export: &str, name: &str) -> Option<u32> {
    let line = own_values(export).find(|l| l.starts_with(&format!("\"{name}\"=dword:")))?;

    u32::from_str_radix(line.split_once("dword:")?.1.trim(), 16).ok()
}

/// What Windows Setup shows, as far as the verdict cares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SetupScreen {
    /// Nothing recognisable (Windows logo, spinner, black, or text this table does not know).
    Unknown,
    /// One of Setup's first pages: language, keyboard, setup option, "Install now".
    Welcome,
    /// The requirements dialog ("This PC can't run Windows 11").
    Blocked,
    /// A page that only comes after the check passed (product key, licence, edition, disk).
    PastCheck,
}

/// Classifies the text Tesseract read from a screenshot. `Blocked` wins over `PastCheck`, which
/// wins over `Welcome`: the "Windows Setup" title bar is on every page. Only Latin, English Setup
/// is understood: the Image's language decides what is on screen.
fn classify_setup_text(text: &str) -> SetupScreen {
    let text = text
        .to_lowercase()
        .replace(['\u{2019}', '\u{2018}', '`', '\u{b4}'], "'")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let has = |needles: &[&str]| needles.iter().any(|n| text.contains(n));
    if has(&[
        "can't run windows",
        "doesn't meet the minimum system requirements",
        "doesn't currently meet windows",
        "does not meet the minimum system requirements",
        // Italian
        "non pu\u{f2} eseguire windows",
        "non soddisfa i requisiti minimi di sistema",
        "non soddisfa attualmente",
        "pc deve supportare tpm",
        "deve supportare l'avvio protetto",
        "must support tpm",
        "must support secure boot",
    ]) {
        SetupScreen::Blocked
    } else if has(&[
        "applicable notices",
        "license terms",
        "which type of installation",
        "where do you want to install",
        "select location to install",
        "installing windows",
        // Italian
        "condizioni di licenza",
        "selezionare il sistema operativo",
        "dove vuoi installare",
        "percorso di installazione",
        "installazione di windows in corso",
    ]) {
        SetupScreen::PastCheck
    } else if has(&[
        "windows setup",
        "language to install",
        "select language settings",
        "select keyboard settings",
        "select setup option",
        "time and currency format",
        "keyboard or input method",
        "install now",
        "i agree everything will be deleted",
        "select the operating system",
        "activate windows",
        "enter the product key",
        "i don't have a product key",
        // Italian
        "selezione immagine",
        "selezionare l'immagine da installare",
        "attiva windows",
        "codice product key",
        "installazione di windows",
        "lingua da installare",
        "formato ora e valuta",
        "metodo di input",
        "opzione di installazione",
        "accetto che tutto",
        "installa ora",
    ]) {
        SetupScreen::Welcome
    } else {
        SetupScreen::Unknown
    }
}

/// Drives Windows Setup through its first pages and watches for the hardware check.
///
/// The verdict has two parts, both read from the screen with Tesseract (no OCR-free signal exists:
/// Windows PE has no serial console and the Drive is read-only to Setup):
///
/// 1. *Setup started*: some frame is classified [`SetupScreen::Welcome`] or later. Until then the
///    frames are only compared with the empty-Drive control, to tell "the firmware never booted the
///    Drive" from "it booted but Setup never appeared".
/// 2. *Past the check*: a frame is classified [`SetupScreen::PastCheck`], a page Setup only
///    reaches once the requirements passed. A [`SetupScreen::Blocked`] frame is the failure
///    (and, for the stock-installer control, the expected result).
///
/// The keystrokes are the unverified part (no real Image was available when this was written):
/// Setup pages differ between Windows 10, 11 22H2 and 11 24H2, so whenever the same recognised
/// page stays on screen the driver cycles through `alt-n` (Next), `alt-i` (Install now), `ret`
/// and `spc` (a checkbox). Every distinct page is saved as `step-NN-<screen>.png` so a human can
/// see what was reached and fix the key table.
struct SetupDriver<'a> {
    watch: Watcher<'a>,
    setup_reached: bool,
    last_screen: SetupScreen,
    seen: Vec<SetupScreen>,
    steps: usize,
    /// The hardware check stopped Setup although the Customization should have bypassed it.
    blocked_early: bool,
}

/// How long a recognised page may sit unchanged before the next key is tried.
const KEY_EVERY: Duration = Duration::from_secs(6);
/// Keys that move a plain Setup page along: Enter presses the default button ("Next" /
/// "Avanti" / "Install now"), whatever the language; the accelerators are the fallback. Never
/// `alt-i`: it is "Indietro" (Back) in Italian.
const SETUP_KEYS: &[&str] = &["ret", "alt-a", "alt-n"];
/// The "I agree everything will be deleted" page: Next stays disabled until the checkbox is
/// ticked, so the keys must tick it exactly once (Tab to it, Space, then Enter on the enabled
/// default button). Cycling blindly would un-tick it again.
const AGREE_KEYS: &[&str] = &["tab", "spc", "ret"];
/// The product key page: the way on is the "I don't have a product key" link, the first Tab stop
/// after the (focused) text box; Enter follows it.
const PRODUCT_KEY_KEYS: &[&str] = &["tab", "ret"];
/// The disk page: the list starts on its first row, which may be the USB Drive (it cannot be
/// installed to, Next stays disabled): try it as it is, then the next row, then back up.
const DISK_KEYS: &[&str] = &["ret", "down", "ret", "up"];

/// The keys to try on the page whose text is `text`.
fn keys_for(text: &str) -> &'static [&'static str] {
    let lower = text.to_lowercase();
    if is_agree_page(text) {
        AGREE_KEYS
    } else if is_disk_page(&normalise(text)) {
        DISK_KEYS
    } else if ["i don't have a product key", "non ho un codice product key"]
        .iter()
        .any(|n| lower.replace('\u{2019}', "'").contains(n))
    {
        PRODUCT_KEY_KEYS
    } else {
        SETUP_KEYS
    }
}

/// The Windows 11 24H2+ "Select setup option" page with its "I agree everything will be
/// deleted" checkbox.
fn is_agree_page(text: &str) -> bool {
    let text = text.to_lowercase();
    ["i agree everything will be deleted", "accetto che tutto"]
        .iter()
        .any(|n| text.contains(n))
}

impl<'a> SetupDriver<'a> {
    fn new(out: &'a Path, control: &'a [Frame]) -> Self {
        Self {
            watch: Watcher::new(out, control),
            setup_reached: false,
            last_screen: SetupScreen::Unknown,
            seen: Vec::new(),
            steps: 0,
            blocked_early: false,
        }
    }

    fn log(&self) -> String {
        format!("{:?}", self.seen)
    }

    /// One sample; returns true once the expected verdict is reached (or can never be).
    fn step(&mut self, sample: &Sample, expect: Expect) -> bool {
        if !self.watch.left_firmware(sample) {
            return false;
        }

        if let Some(text) = self.watch.read(sample, Duration::ZERO) {
            let screen = classify_setup_text(&text);
            if self.watch.is_new_page() || self.seen.last() != Some(&screen) {
                self.seen.push(screen);
                self.steps += 1;
                let png = self
                    .watch
                    .out
                    .join(format!("step-{:02}-{screen:?}.png", self.steps));
                let _ = fs::write(&png, sample.frame.to_png());
                eprintln!("  screen {}: {screen:?} ({})", self.steps, png.display());
            }
            self.last_screen = screen;
            self.setup_reached |= screen != SetupScreen::Unknown;
        }

        match (self.last_screen, expect) {
            (SetupScreen::PastCheck, Expect::PastCheck)
            | (SetupScreen::Blocked, Expect::BlockedByCheck) => return true,
            // Failing early is the point: a blocked dialog will not go away on its own. The
            // caller fails the test, after it saved the last frame and the screen log.
            (SetupScreen::Blocked, Expect::PastCheck) => {
                self.blocked_early = true;
                return true;
            }
            _ => {}
        }

        self.watch
            .keep_moving(sample, self.last_screen == SetupScreen::Unknown);
        false
    }
}

/// Whether two OCR readings are of one page: most of their words are shared (a spinner or a
/// misread word does not make a new page, a different heading and body does).
fn same_page(a: &str, b: &str) -> bool {
    let words = |t: &str| -> std::collections::HashSet<String> {
        t.to_lowercase()
            .split(|c: char| !c.is_alphanumeric())
            .filter(|w| w.len() > 2)
            .map(str::to_owned)
            .collect()
    };
    let (a, b) = (words(a), words(b));
    let shared = a.intersection(&b).count();
    let total = a.union(&b).count();
    total == 0 || shared * 10 >= total * 6
}

/// Reads the text on a screenshot with Tesseract.
fn ocr(frame: &Frame, scratch: &Path) -> String {
    ocr_scaled(frame, scratch, true)
}

/// [`ocr`], with the frame doubled or at its own size.
fn ocr_scaled(frame: &Frame, scratch: &Path, doubled: bool) -> String {
    let png = scratch.join("ocr-input.png");
    let input = if doubled {
        frame.doubled()
    } else {
        frame.clone()
    };
    fs::write(&png, input.to_png()).unwrap();
    let mut cmd = Command::new("tesseract");
    cmd.arg(&png).args(["stdout", "--psm", "11"]);
    if let Some(dir) =
        std::env::var_os(TESSDATA_ENV).or_else(|| std::env::var_os("TESSDATA_PREFIX"))
    {
        cmd.arg("--tessdata-dir").arg(dir);
    }
    cmd.args(["-l", &ocr_languages()]);
    cmd.stderr(Stdio::null())
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default()
}

/// Tesseract language codes joined with `+` (`FLUORO_OCR_LANGS`, default `eng`).
fn ocr_languages() -> String {
    std::env::var(OCR_LANGS_ENV).unwrap_or_else(|_| "eng".into())
}

/// The verdict table runs in the default `cargo test`: it needs no VM.
mod setup_screens {
    use super::*;

    #[test]
    fn the_requirements_dialog_is_blocked_even_under_the_setup_title() {
        let text = "Windows 11 Setup\nThis PC can\u{2019}t run Windows 11\nThis PC doesn't meet the minimum system requirements to install this version of Windows.";
        assert_eq!(classify_setup_text(text), SetupScreen::Blocked);
    }

    #[test]
    fn the_bios_secure_boot_message_is_blocked() {
        let text = "This PC doesn't currently meet Windows 11 system requirements. Secure Boot";
        assert_eq!(classify_setup_text(text), SetupScreen::Blocked);
    }

    #[test]
    fn pages_after_the_check_are_past_it() {
        for text in [
            "Windows Setup Applicable notices and license terms",
            "Windows Setup Where do you want to install Windows?",
        ] {
            assert_eq!(classify_setup_text(text), SetupScreen::PastCheck, "{text}");
        }
    }

    #[test]
    fn the_first_pages_are_welcome() {
        for text in [
            "Windows Setup Languages to install: English (United States) Time and currency format",
            "Windows 11 Setup Select setup option I agree everything will be deleted",
            "Install now",
        ] {
            assert_eq!(classify_setup_text(text), SetupScreen::Welcome, "{text}");
        }
    }

    #[test]
    fn the_italian_requirements_dialog_is_blocked() {
        let text = "Installazione di Windows 11 Questo PC non pu\u{f2} eseguire Windows 11 Il PC non soddisfa i requisiti minimi di sistema per l'installazione di questa versione di Windows.";
        assert_eq!(classify_setup_text(text), SetupScreen::Blocked);
    }

    #[test]
    fn the_new_setup_requirements_dialog_is_blocked_as_tesseract_reads_it() {
        // Read from the 26300 Italian Setup: the heading wraps and "i" came out as "|".
        let text = "Installazione di Windows 11\nQuesto PC non soddisfa attualmente |\nrequisiti di sistema di Windows 11\nEcco perch\u{e9}:\n\u{20ac} 11 PC deve supportare TPM 2.0.\n\u{20ac} 11 PC deve supportare l'avvio protetto.";
        assert_eq!(classify_setup_text(text), SetupScreen::Blocked);
        let english =
            "Windows 11 Setup The PC must support TPM 2.0. The PC must support Secure Boot.";
        assert_eq!(classify_setup_text(english), SetupScreen::Blocked);
    }

    #[test]
    fn the_italian_pages_after_the_check_are_past_it() {
        for text in [
            "Installazione di Windows Avvisi e condizioni di licenza applicabili",
            "Installazione di Windows 11 Dove vuoi installare Windows 11?",
            "Installazione di Windows 11 Seleziona il percorso di installazione Windows 11 Aggiorna Carica driver",
        ] {
            assert_eq!(classify_setup_text(text), SetupScreen::PastCheck, "{text}");
        }
    }

    #[test]
    fn the_edition_page_is_not_past_the_check_on_new_setups() {
        // Windows 11 24H2+ checks the hardware when Next is pressed on the edition page.
        for text in [
            "Installazione di Windows 11 Selezione immagine Selezionare l'immagine da installare. Sistema operativo: Avanti",
            "Windows 11 Setup Select the operating system you want to install",
        ] {
            assert_eq!(classify_setup_text(text), SetupScreen::Welcome, "{text}");
        }
    }

    #[test]
    fn the_product_key_page_is_not_past_the_check_on_new_setups() {
        // Windows 11 24H2+ asks for the key before it checks the hardware.
        for text in [
            "Windows Setup Activate Windows Enter the product key I don't have a product key",
            "Installazione di Windows 11 Codice Product Key Non ho un codice Product Key",
        ] {
            assert_eq!(classify_setup_text(text), SetupScreen::Welcome, "{text}");
            assert_eq!(keys_for(text), PRODUCT_KEY_KEYS, "{text}");
        }
    }

    #[test]
    fn the_italian_first_pages_are_welcome() {
        for text in [
            "Installazione di Windows 11 Lingua da installare: Italiano (Italia) Formato ora e valuta Tastiera o metodo di input",
            "Installazione di Windows 11 Seleziona opzione di installazione Accetto che tutto verr\u{e0} eliminato",
            "Installazione di Windows 11 Installa",
        ] {
            assert_eq!(classify_setup_text(text), SetupScreen::Welcome, "{text}");
        }
    }

    #[test]
    fn the_agreement_page_gets_the_checkbox_keys_in_both_languages() {
        for text in [
            "Windows 11 Setup Select setup option I agree everything will be deleted",
            "Seleziona l'opzione di installazione Accetto che tutto venga eliminato, inclusi file, app e impostazioni",
        ] {
            assert_eq!(keys_for(text), AGREE_KEYS, "{text}");
        }
        assert_eq!(
            keys_for("Seleziona le impostazioni della lingua"),
            SETUP_KEYS
        );
    }

    #[test]
    fn the_disk_page_gets_the_selection_keys() {
        for text in [
            "Where do you want to install Windows 11?",
            "Installazione di Windows 11 Seleziona il percorso di installazione Windows 11",
        ] {
            assert_eq!(keys_for(text), DISK_KEYS, "{text}");
        }
    }

    #[test]
    fn the_italian_setup_option_page_is_a_setup_page() {
        let text = "Seleziona l'opzione di installazione Installa Windows 11 Ripristina il PC";
        assert_eq!(classify_setup_text(text), SetupScreen::Welcome);
    }

    #[test]
    fn doubling_a_frame_keeps_its_colours_and_doubles_its_size() {
        let frame = Frame {
            width: 2,
            height: 1,
            rgb: vec![0, 0, 0, 200, 100, 50],
        };
        let big = frame.doubled();
        assert_eq!((big.width, big.height), (4, 2));
        assert_eq!(&big.rgb[..3], &[0, 0, 0]);
        assert_eq!(&big.rgb[9..12], &[200, 100, 50]);
        assert_eq!(big.rgb.len(), 4 * 2 * 3);
    }

    #[test]
    fn two_readings_of_one_page_are_the_same_page_and_two_pages_are_not() {
        let language = "Installazione di Windows 11 Seleziona le impostazioni della lingua Lingua da installare Italiano (Italia) Formato ora e valuta Avanti Indietro";
        let language_ragged = "Installazione di Windows 11 Seleziona le impostazioni della Lingua da installare Italiano Italia Formato ora valuta Avanti";
        let option = "Installazione di Windows 11 Seleziona l'opzione di installazione Installa Windows 11 Ripristina il PC Accetto che tutto venga eliminato Avanti Indietro";
        assert!(same_page(language, language_ragged));
        assert!(!same_page(language, option));
    }

    #[test]
    fn registry_exports_are_read_as_strings_and_numbers() {
        let export = "Windows Registry Editor Version 5.00\n\n[\\Key]\n\"Default\"=hex(1):30,00,34,00,30,00,39,00,00,00\n\"Flag\"=dword:00000003\n\n[\\Key\\Sub]\n\"Default\"=hex(1):58,00,00,00\n";
        assert_eq!(reg_string(export, "Default").as_deref(), Some("0409"));
        assert_eq!(reg_dword(export, "Flag"), Some(3));
        assert_eq!(reg_string(export, "Missing"), None);
        assert_eq!(reg_dword(export, "Default"), None);
    }

    #[test]
    fn registry_values_of_a_subkey_are_not_the_keys_own() {
        let export = "Windows Registry Editor Version 5.00\n\n[\\Key]\n\"Own\"=dword:00000001\n\n[\\Key\\Sub]\n\"Flag\"=dword:00000003\n\"Name\"=hex(1):58,00,00,00\n";
        assert_eq!(reg_dword(export, "Own"), Some(1));
        assert_eq!(reg_dword(export, "Flag"), None);
        assert_eq!(reg_string(export, "Name"), None);
    }

    #[test]
    fn the_installing_page_is_told_from_the_disk_page_and_the_reboot() {
        assert!(is_installing_page(
            "installazione di windows 11 in corso 12%"
        ));
        assert!(is_installing_page(
            "installing windows 11 getting files ready"
        ));
        assert!(!is_installing_page("dove vuoi installare windows 11?"));
        assert!(!is_installing_page("installazione di windows 11 avanti"));
        // The garbled start does not matter, the stem does.
        assert!(is_rebooted_into_media(
            "hai iato un aggiornamento ed eseguito l'avvio dal supporto"
        ));
        assert!(!is_rebooted_into_media(
            "installazione di windows 11 in corso"
        ));
    }

    #[test]
    fn the_desktop_is_told_by_its_taskbar_or_its_recycle_bin() {
        assert!(is_taskbar("q cerca 2:12 pm 12/14/2026"));
        assert!(is_taskbar("search 2:12 pm"));
        // Not the search box: a word that merely contains it.
        for text in ["ricerca aggiornamenti", "cercando", "research tools"] {
            assert!(!is_taskbar(text), "{text}");
        }
        assert!(is_desktop("cestino microsoft edge"));
        assert!(is_desktop("recycle bin"));
        // "searching for updates" is a Setup page, not a taskbar.
        assert!(!is_desktop(
            "installazione di windows 11 in corso cerca aggiornamenti"
        ));
        assert!(!is_desktop(""));
        assert!(!is_taskbar(""));
    }

    #[test]
    fn cropping_a_frame_keeps_the_bottom_rows() {
        let frame = Frame {
            width: 1,
            height: 3,
            rgb: vec![1, 1, 1, 2, 2, 2, 3, 3, 3],
        };
        let bottom = frame.bottom(2);
        assert_eq!((bottom.width, bottom.height), (1, 2));
        assert_eq!(bottom.rgb, vec![2, 2, 2, 3, 3, 3]);
        assert_eq!(frame.bottom(9).height, 3);
    }

    #[test]
    fn a_logo_or_noise_is_unknown() {
        assert_eq!(classify_setup_text(""), SetupScreen::Unknown);
        assert_eq!(
            classify_setup_text("Starting Windows"),
            SetupScreen::Unknown
        );
    }
}

fn boots(firmware: Firmware) {
    let Some(image) = image_from_env() else {
        return;
    };
    let out = out_dir(firmware);
    let timeout = Duration::from_secs(env_num(TIMEOUT_ENV, 240));
    let setup = Setup::discover(firmware, &out);

    let drive_size = (fs::metadata(&image).unwrap().len() + (64 << 20)).next_multiple_of(1 << 20);
    let flashed = out.join("flashed-drive.img");
    flash_onto_file(
        &image,
        &flashed,
        drive_size,
        true,
        Customization::default(),
        FlashOptions::default(),
    );

    let control = control_boot(&setup, drive_size);

    eprintln!(
        "[{}] booting the flashed Drive, up to {}s",
        firmware.name(),
        timeout.as_secs()
    );
    let mut stable = 0;
    let boot = run_vm(&setup, &flashed, "flashed", timeout, |sample| {
        let novel = sample.serial_marker.is_some()
            || (sample.frame.has_content()
                && !control.frames.iter().any(|f| f.same_screen(sample.frame)));
        stable = if novel { stable + 1 } else { 0 };
        stable >= 2
    });

    if let Some(last) = boot.frames.last() {
        let png = out.join(format!("{}-last-frame.png", firmware.name()));
        fs::write(&png, last.to_png()).unwrap();
        eprintln!("[{}] last frame: {}", firmware.name(), png.display());
    }
    eprintln!(
        "[{}] serial log: {}",
        firmware.name(),
        out.join("flashed.serial.log").display()
    );

    assert!(
        boot.reached,
        "{}: the flashed Drive never left the firmware's own screens within {}s \
         (screenshots and logs in {})",
        firmware.name(),
        timeout.as_secs(),
        out.display()
    );
    eprintln!(
        "[{}] BOOTED after {:.0}s{}",
        firmware.name(),
        boot.elapsed.as_secs_f64(),
        boot.marker
            .map(|m| format!(" (serial: {m:?})"))
            .unwrap_or_default()
    );
}

// ---------------------------------------------------------------- setup

fn image_from_env() -> Option<PathBuf> {
    env_image(IMAGE_ENV, "a hybrid Linux Image (.iso)")
}

/// The Image named by `var`, or a clear "SKIPPED" line and `None`.
fn env_image(var: &str, what: &str) -> Option<PathBuf> {
    match std::env::var_os(var).map(PathBuf::from) {
        Some(p) if p.is_file() => Some(p),
        Some(p) => {
            eprintln!("SKIPPED: {var}={} is not a file", p.display());
            None
        }
        None => {
            eprintln!("SKIPPED: set {var} to {what} to run this part of the VM boot suite");
            None
        }
    }
}

fn out_dir(firmware: Firmware) -> PathBuf {
    out_dir_named(firmware.name())
}

fn out_dir_named(name: &str) -> PathBuf {
    let base = std::env::var_os(OUT_ENV)
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("fluoro-vm-boot"));
    let dir = base.join(name);
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

/// Everything QEMU needs for one firmware.
#[derive(Clone)]
struct Setup {
    firmware: Firmware,
    ovmf_code: Option<PathBuf>,
    ovmf_vars: Option<PathBuf>,
    out: PathBuf,
    memory_mb: u32,
    cpus: u32,
    /// A second disk (a target for an installation), attached as SATA after the USB Drive in the
    /// boot order.
    target_disk: Option<PathBuf>,
    /// Let the guest reboot (an installation does, several times). Default: QEMU exits on reset.
    allow_reboot: bool,
    /// Once the run is over, ask the guest to power off with ACPI and wait this long for it
    /// before killing QEMU, so an installed Windows flushes its registry hives.
    graceful_shutdown: Option<Duration>,
}

impl Setup {
    fn discover(firmware: Firmware, out: &Path) -> Self {
        let qemu = Command::new("qemu-system-x86_64").arg("--version").output();
        assert!(
            qemu.is_ok_and(|o| o.status.success()),
            "qemu-system-x86_64 is not on the PATH (install QEMU, see native/tests/vm_boot/README.md)"
        );
        let (ovmf_code, ovmf_vars) = if firmware == Firmware::Uefi {
            (
                Some(find(
                    OVMF_CODE_ENV,
                    &[
                        "/usr/share/OVMF/OVMF_CODE_4M.fd",
                        "/usr/share/OVMF/OVMF_CODE.fd",
                        "/usr/share/edk2/ovmf/OVMF_CODE.fd",
                        "/usr/share/edk2-ovmf/x64/OVMF_CODE.fd",
                        "/usr/share/edk2/x64/OVMF_CODE.4m.fd",
                    ],
                    "OVMF code",
                )),
                Some(find(
                    OVMF_VARS_ENV,
                    &[
                        "/usr/share/OVMF/OVMF_VARS_4M.fd",
                        "/usr/share/OVMF/OVMF_VARS.fd",
                        "/usr/share/edk2/ovmf/OVMF_VARS.fd",
                        "/usr/share/edk2-ovmf/x64/OVMF_VARS.fd",
                        "/usr/share/edk2/x64/OVMF_VARS.4m.fd",
                    ],
                    "OVMF variable store",
                )),
            )
        } else {
            (None, None)
        };
        Self {
            firmware,
            ovmf_code,
            ovmf_vars,
            out: out.to_path_buf(),
            memory_mb: 1536,
            cpus: 2,
            target_disk: None,
            allow_reboot: false,
            graceful_shutdown: None,
        }
    }
}

fn find(env: &str, candidates: &[&str], what: &str) -> PathBuf {
    if let Some(p) = std::env::var_os(env).map(PathBuf::from) {
        assert!(p.is_file(), "{env}={} is not a file", p.display());
        return p;
    }
    candidates
        .iter()
        .map(PathBuf::from)
        .find(|p| p.is_file())
        .unwrap_or_else(|| {
            panic!(
                "{what} not found; install OVMF (see native/tests/vm_boot/README.md) or set {env}"
            )
        })
}

// ---------------------------------------------------------------- flash

/// Flashes `image` onto a fresh sparse file of `size` bytes standing in for a Drive, with the
/// production engine, and asserts the Flash succeeded.
fn flash_onto_file(
    image: &Path,
    drive_file: &Path,
    size: u64,
    verify: bool,
    customization: Customization,
    options: FlashOptions,
) {
    File::create(drive_file).unwrap().set_len(size).unwrap();
    let drive = Drive {
        id: "vm-stick".into(),
        name: "VM stick".into(),
        size_bytes: size,
        device_path: drive_file.to_string_lossy().into_owned(),
        removable: true,
        usb: true,
        system: false,
    };
    let events = Arc::new(Mutex::new(Vec::new()));
    let sink = events.clone();
    start_flash(
        FlashRequest {
            image_path: image.to_path_buf(),
            drive_id: drive.id.clone(),
            verify,
            customization,
            options,
        },
        Arc::new(FakeDriveEnumerator::new(vec![drive])),
        Arc::new(FileDriveAccess::new()),
        Box::new(move |e| sink.lock().unwrap().push(e)),
    )
    .join();
    let events = events.lock().unwrap();
    assert_eq!(
        events.last(),
        Some(&FlashEvent::Succeeded),
        "the Flash did not succeed: {:?}",
        events.last()
    );
}

// ---------------------------------------------------------------- QEMU

struct Sample<'a> {
    frame: &'a Frame,
    serial_marker: Option<&'static str>,
    monitor: &'a UnixStream,
}

impl Sample<'_> {
    /// Types a key (QEMU `sendkey` syntax: `ret`, `spc`, `alt-n`, ...) into the VM.
    fn send_key(&self, key: &str) {
        eprintln!("  key: {key}");
        self.monitor_command(&format!("sendkey {key}"));
    }

    /// Runs one QEMU monitor command.
    fn monitor_command(&self, command: &str) {
        let _ = (&*self.monitor).write_all(format!("{command}\n").as_bytes());
    }

    /// Unplugs the USB Drive and resets the guest: what an installation needs after its first
    /// reboot, when the firmware would otherwise boot the installation media again (Setup then
    /// asks "you started an upgrade and booted from the installation media").
    fn eject_usb_drive_and_reset(&self) {
        eprintln!("  ejecting the USB Drive and resetting the guest");
        self.monitor_command("device_del usbstick");
        sleep(Duration::from_secs(2));
        self.monitor_command("system_reset");
    }
}

struct Run {
    frames: Vec<Frame>,
    reached: bool,
    marker: Option<&'static str>,
    elapsed: Duration,
    /// The guest powered itself off (exit status 0) within `graceful_shutdown` of the ACPI request.
    shut_down: bool,
}

struct Vm {
    child: Child,
}

impl Drop for Vm {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Boots `disk` as a USB disk and samples the screen once a second until `done` says the boot
/// was reached or `limit` runs out.
fn run_vm(
    setup: &Setup,
    disk: &Path,
    tag: &str,
    limit: Duration,
    mut done: impl FnMut(&Sample) -> bool,
) -> Run {
    let out = &setup.out;
    let monitor = out.join(format!("{tag}.monitor.sock"));
    let serial = out.join(format!("{tag}.serial.log"));
    let qemu_log = out.join(format!("{tag}.qemu.log"));
    let _ = fs::remove_file(&monitor);

    let mut cmd = Command::new("qemu-system-x86_64");
    cmd.args(["-machine", "q35", "-cpu", "max"])
        .args(["-smp", &setup.cpus.to_string()])
        .args(["-m", &setup.memory_mb.to_string()])
        .args(["-accel", "kvm", "-accel", "tcg"])
        .args(["-display", &display_arg(), "-vga", "std"])
        .args(["-nic", "none"])
        .args(["-serial", &format!("file:{}", serial.display())])
        .args([
            "-monitor",
            &format!("unix:{},server,nowait", monitor.display()),
        ])
        .args(["-device", "qemu-xhci,id=xhci"])
        .args([
            "-drive",
            &format!("if=none,id=stick,format=raw,file={}", disk.display()),
        ])
        .args([
            "-device",
            "usb-storage,bus=xhci.0,drive=stick,bootindex=0,id=usbstick",
        ]);
    if !setup.allow_reboot {
        cmd.arg("-no-reboot");
    }
    if let Some(target) = &setup.target_disk {
        cmd.args(["-device", "ich9-ahci,id=ahci"])
            .args([
                "-drive",
                &format!("if=none,id=target,format=raw,file={}", target.display()),
            ])
            .args(["-device", "ide-hd,bus=ahci.0,drive=target,bootindex=1"]);
    }
    if setup.firmware == Firmware::Uefi {
        let vars = out.join(format!("{tag}.OVMF_VARS.fd"));
        fs::copy(setup.ovmf_vars.as_ref().unwrap(), &vars).unwrap();
        cmd.args([
            "-drive",
            &format!(
                "if=pflash,format=raw,unit=0,readonly=on,file={}",
                setup.ovmf_code.as_ref().unwrap().display()
            ),
        ])
        .args([
            "-drive",
            &format!("if=pflash,format=raw,unit=1,file={}", vars.display()),
        ]);
    }
    let log = File::create(&qemu_log).unwrap();
    cmd.stdin(Stdio::null())
        .stderr(Stdio::from(log.try_clone().unwrap()))
        .stdout(Stdio::from(log));
    let mut vm = Vm {
        child: cmd.spawn().expect("failed to start qemu-system-x86_64"),
    };

    let mut sock = connect(&monitor, &mut vm, &qemu_log);
    let shot = out.join(format!("{tag}.screen.ppm"));
    let started = Instant::now();
    let mut frames: Vec<Frame> = Vec::new();
    let mut reached = false;
    let mut marker = None;
    while started.elapsed() < limit {
        sleep(SAMPLE_EVERY);
        if let Ok(Some(status)) = vm.child.try_wait() {
            panic!(
                "qemu exited early ({status}); log:\n{}",
                fs::read_to_string(&qemu_log).unwrap_or_default()
            );
        }
        let _ = fs::remove_file(&shot);
        let _ = sock.write_all(format!("screendump {}\n", shot.display()).as_bytes());
        sleep(Duration::from_millis(300));
        let Some(frame) = fs::read(&shot).ok().and_then(|b| Frame::from_ppm(&b)) else {
            continue;
        };
        let serial_marker = fs::read(&serial).ok().and_then(|b| {
            let text = String::from_utf8_lossy(&b).into_owned();
            SERIAL_MARKERS.iter().copied().find(|m| text.contains(m))
        });
        let hit = done(&Sample {
            frame: &frame,
            serial_marker,
            monitor: &sock,
        });
        frames.push(frame);
        if hit {
            reached = true;
            marker = serial_marker;
            break;
        }
    }
    let elapsed = started.elapsed();
    let mut shut_down = false;
    if let (true, Some(grace)) = (reached, setup.graceful_shutdown) {
        let _ = sock.write_all(b"system_powerdown\n");
        let deadline = Instant::now() + grace;
        while Instant::now() < deadline {
            if let Ok(Some(status)) = vm.child.try_wait() {
                shut_down = status.success();
                break;
            }
            sleep(Duration::from_secs(2));
        }
    }
    Run {
        frames,
        reached,
        marker,
        elapsed,
        shut_down,
    }
}

/// QEMU's `-display` value: headless by default, a window on the desktop with
/// `FLUORO_VM_DISPLAY=gtk` (no grab on hover: keys always go through the monitor, never the window).
fn display_arg() -> String {
    match std::env::var(DISPLAY_ENV).as_deref() {
        Ok("gtk") => "gtk,grab-on-hover=off,zoom-to-fit=on".into(),
        Ok("none") | Err(_) => "none".into(),
        Ok(other) => panic!("{DISPLAY_ENV}={other}: expected `none` or `gtk`"),
    }
}

fn connect(socket: &Path, vm: &mut Vm, qemu_log: &Path) -> UnixStream {
    for _ in 0..100 {
        if let Ok(Some(status)) = vm.child.try_wait() {
            panic!(
                "qemu exited early ({status}); log:\n{}",
                fs::read_to_string(qemu_log).unwrap_or_default()
            );
        }
        if let Ok(mut s) = UnixStream::connect(socket) {
            // Drain the banner and keep draining the replies so QEMU never blocks writing them.
            let mut reader = s.try_clone().unwrap();
            std::thread::spawn(move || {
                let mut buf = [0u8; 4096];
                while reader.read(&mut buf).is_ok_and(|n| n > 0) {}
            });
            let _ = s.flush();
            return s;
        }
        sleep(Duration::from_millis(100));
    }
    panic!("the QEMU monitor socket never appeared");
}

// ---------------------------------------------------------------- frames

/// One screenshot: RGB pixels.
#[derive(Clone)]
struct Frame {
    width: usize,
    height: usize,
    rgb: Vec<u8>,
}

impl Frame {
    /// Parses a binary PPM (`P6`) as written by the QEMU monitor's `screendump`.
    fn from_ppm(bytes: &[u8]) -> Option<Self> {
        let mut pos = 0;
        let mut token = || -> Option<String> {
            while bytes.get(pos)?.is_ascii_whitespace() {
                pos += 1;
            }
            let start = pos;
            while !bytes.get(pos)?.is_ascii_whitespace() {
                pos += 1;
            }
            Some(String::from_utf8_lossy(&bytes[start..pos]).into_owned())
        };
        if token()? != "P6" {
            return None;
        }
        let width: usize = token()?.parse().ok()?;
        let height: usize = token()?.parse().ok()?;
        if token()? != "255" {
            return None;
        }
        let data = bytes.get(pos + 1..)?;
        (data.len() == width * height * 3).then(|| Self {
            width,
            height,
            rgb: data.to_vec(),
        })
    }

    /// The last `rows` rows (all of them when there are fewer).
    fn bottom(&self, rows: usize) -> Frame {
        let rows = rows.min(self.height);
        Frame {
            width: self.width,
            height: rows,
            rgb: self.rgb[(self.height - rows) * self.width * 3..].to_vec(),
        }
    }

    /// The frame at twice the size, bilinearly interpolated: Setup's 9 pt text is too small for
    /// Tesseract at 1280x800 and reads well at 2x.
    fn doubled(&self) -> Frame {
        let (w, h) = (self.width, self.height);
        let mut rgb = Vec::with_capacity(w * h * 4 * 3);
        for y in 0..h * 2 {
            let fy = ((y as f32 + 0.5) / 2.0 - 0.5).clamp(0.0, (h - 1) as f32);
            let (y0, ty) = (fy.floor() as usize, fy.fract());
            let y1 = (y0 + 1).min(h - 1);
            for x in 0..w * 2 {
                let fx = ((x as f32 + 0.5) / 2.0 - 0.5).clamp(0.0, (w - 1) as f32);
                let (x0, tx) = (fx.floor() as usize, fx.fract());
                let x1 = (x0 + 1).min(w - 1);
                for c in 0..3 {
                    let at = |xx: usize, yy: usize| f32::from(self.rgb[(yy * w + xx) * 3 + c]);
                    let top = at(x0, y0) * (1.0 - tx) + at(x1, y0) * tx;
                    let bottom = at(x0, y1) * (1.0 - tx) + at(x1, y1) * tx;
                    rgb.push((top * (1.0 - ty) + bottom * ty).round() as u8);
                }
            }
        }
        Frame {
            width: w * 2,
            height: h * 2,
            rgb,
        }
    }

    /// A frame that is not (nearly) all black.
    fn has_content(&self) -> bool {
        let (pixels, _) = self.rgb.as_chunks::<3>();
        pixels.iter().filter(|p| p.iter().any(|&c| c > 40)).count() * 200 > self.width * self.height
    }

    fn same_screen(&self, other: &Frame) -> bool {
        if self.width != other.width || self.height != other.height {
            return false;
        }
        let (mine, _) = self.rgb.as_chunks::<3>();
        let (theirs, _) = other.rgb.as_chunks::<3>();
        let differing = mine.iter().zip(theirs).filter(|(a, b)| a != b).count();
        (differing as f64) / ((self.width * self.height) as f64) < DIFFERENT_PIXELS
    }

    /// Uncompressed PNG, enough to look at the screenshot.
    fn to_png(&self) -> Vec<u8> {
        let mut raw = Vec::with_capacity((self.width * 3 + 1) * self.height);
        for row in self.rgb.chunks_exact(self.width * 3) {
            raw.push(0);
            raw.extend_from_slice(row);
        }
        let mut z = vec![0x78, 0x01];
        let mut chunks = raw.chunks(65535).peekable();
        while let Some(c) = chunks.next() {
            z.push(u8::from(chunks.peek().is_none()));
            z.extend((c.len() as u16).to_le_bytes());
            z.extend((!(c.len() as u16)).to_le_bytes());
            z.extend_from_slice(c);
        }
        let (mut a, mut b) = (1u32, 0u32);
        for &x in &raw {
            a = (a + u32::from(x)) % 65521;
            b = (b + a) % 65521;
        }
        z.extend(((b << 16) | a).to_be_bytes());

        let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
        let mut ihdr = Vec::new();
        ihdr.extend((self.width as u32).to_be_bytes());
        ihdr.extend((self.height as u32).to_be_bytes());
        ihdr.extend([8, 2, 0, 0, 0]);
        png_chunk(&mut png, b"IHDR", &ihdr);
        png_chunk(&mut png, b"IDAT", &z);
        png_chunk(&mut png, b"IEND", &[]);
        png
    }
}

fn png_chunk(out: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    out.extend((data.len() as u32).to_be_bytes());
    out.extend(kind);
    out.extend(data);
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in kind.iter().chain(data) {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    out.extend((!crc).to_be_bytes());
}
