# Seam C: VM boot suite (Linux)

Flashes a real hybrid Linux Image onto a file-backed Drive with the production Flash engine, attaches the file to QEMU as a USB disk and boots it under UEFI (OVMF) and legacy BIOS (SeaBIOS). Slow and opt-in: the tests are `#[ignore]`d, so `cargo test` never runs them. Real Images are never committed.

## Run

```bash
export PATH=$HOME/.cargo/bin:$PATH
cd native
FLUORO_TEST_LINUX_IMAGE=/path/to/distro.iso \
  cargo test -p fluoro-core --test vm_boot -- --ignored --nocapture
```

Without `FLUORO_TEST_LINUX_IMAGE` (or when it is not a file) each test prints `SKIPPED: ...` and passes. A missing QEMU or OVMF fails with a message saying what to install.

| Variable | Meaning | Default |
|---|---|---|
| `FLUORO_TEST_LINUX_IMAGE` | Hybrid Linux Image to flash and boot | unset: skip |
| `FLUORO_VM_TIMEOUT_SECS` | Boot timeout per firmware | 240 |
| `FLUORO_VM_OUT_DIR` | Screenshots (PNG), serial logs, QEMU logs | `$TMPDIR/fluoro-vm-boot` |
| `FLUORO_VM_DISPLAY` | `none` (headless) or `gtk` (a window on your desktop, to watch the run) | `none` |
| `FLUORO_OVMF_CODE`, `FLUORO_OVMF_VARS` | OVMF code and variable-store files | searched in the usual distro paths |

## Prerequisites

- `qemu-system-x86_64` on the `PATH` (KVM is used when `/dev/kvm` is accessible, otherwise TCG: much slower, raise the timeout).
- UEFI: OVMF. Debian/Ubuntu: `apt install ovmf` (provides `/usr/share/OVMF/OVMF_CODE_4M.fd` and `OVMF_VARS_4M.fd`). Fedora/Arch: `edk2-ovmf`.
- BIOS: SeaBIOS is QEMU's built-in default firmware. Debian/Ubuntu: `apt install seabios` (QEMU's `qemu-system-x86` already depends on it).

## How "booted" is decided

No OCR. Each firmware is first booted from an empty Drive of the same size for 30 s (the control): that is everything the firmware paints on its own. The flashed Drive has booted when, on two consecutive one-second samples, the screen shows something the control never showed (the bootloader menu or prompt, the kernel, the live environment) or the serial console carries a bootloader or kernel marker (`GNU GRUB`, `ISOLINUX`, `Linux version`, ...). The last frame is saved as `<firmware>-last-frame.png` for a human to check, and a timeout fails the test.

Checked against Alpine standard 3.25.0 (x86_64): UEFI reaches GRUB, BIOS reaches the ISOLINUX prompt, both in about 3 s with KVM. The same Image with its boot sector zeroed fails the BIOS test.

## Windows boot records (synthetic Extract Drive, BIOS)

No Windows Image is needed and no environment variable is set. `an_mbr_windows_drive_hands_over_to_bootmgr_under_legacy_bios` builds a tiny Windows installer Image whose `bootmgr` is a 16-bit stub that writes `FLUORO-BOOTMGR-STUB` to COM1, flashes it with the production engine (MBR), boots it under SeaBIOS and waits for that marker on the serial console: it proves the Windows MBR boot code, the FAT32 boot record and the `bootmgr` lookup/load/jump work. `a_gpt_windows_drive_does_not_boot_under_legacy_bios` checks the same Drive flashed with GPT does not reach it (GPT is UEFI only).

```bash
cd native
cargo test -p fluoro-core --test vm_boot -- --ignored --nocapture windows_drive
```

It does not replace the real-Image Windows suite of ticket 13 (a real `bootmgr`, UEFI).


# Windows Setup (ticket 13)

Flashes a real Windows installer Image (`Extract`, FAT32) with the **requirements Customization** (and the online-account one) onto a file-backed Drive, boots it in a VM **without a TPM** (QEMU has none unless `-tpmdev` is given; OVMF is the plain non-Secure-Boot build, 4 GiB RAM) and decides whether Windows Setup started and got past the hardware requirements check. UEFI (OVMF) and legacy BIOS (SeaBIOS). A real Image is never committed and never downloaded by the suite.

## Run (maintainer, one command)

```bash
export PATH=$HOME/.cargo/bin:$PATH
cd native
FLUORO_TEST_WINDOWS_IMAGE=/path/to/Win11_x64.iso \
  cargo test -p fluoro-core --test vm_boot -- --ignored --nocapture windows_setup --test-threads=1
# the control (stock installer must stop on the check; needs a Windows 11 Image):
FLUORO_TEST_WINDOWS_IMAGE=/path/to/Win11_x64.iso FLUORO_TEST_WINDOWS_STOCK_CONTROL=1 \
  cargo test -p fluoro-core --test vm_boot -- --ignored --nocapture a_stock_windows_11 --test-threads=1
```

Add `DISPLAY=:0 FLUORO_VM_DISPLAY=gtk` (use your `$DISPLAY`) to **watch the run live** in a QEMU window.

Without `FLUORO_TEST_WINDOWS_IMAGE` (or when it is not a file) each test prints `SKIPPED: ...` and passes. Extra prerequisite on top of the Linux suite: `tesseract` on the `PATH` (`apt install tesseract-ocr`); a missing one fails the test. Use KVM: Windows PE under TCG takes far longer than the default timeout. The Drive is the Image size plus 256 MiB (sparse file), and Extract needs room in `$TMPDIR` for the edited `boot.wim` (0.5 to 1 GB): `/tmp` is often a small RAM disk, so point `TMPDIR` and `FLUORO_VM_OUT_DIR` at a disk with 20 GB free. Each firmware leaves about 8 GB of Drive files (`*.img`) in its out directory; the whole out directory can be deleted at any time.

| Variable | Meaning | Default |
|---|---|---|
| `FLUORO_TEST_WINDOWS_IMAGE` | Windows installer Image to flash and boot | unset: skip |
| `FLUORO_TEST_WINDOWS_STOCK_CONTROL` | Also run the stock-installer control | unset: skip |
| `FLUORO_VM_WINDOWS_TIMEOUT_SECS` | Timeout per firmware | 900 |
| `FLUORO_VM_WINDOWS_MEMORY_MB` | VM RAM (kept at 4096 so the RAM check is not what fails; drop it to 2048 to also exercise `BypassRAMCheck`) | 4096 |
| `FLUORO_VM_DISPLAY` | `none` (headless) or `gtk` (a window on your desktop; no grab on hover, keys always go through the QEMU monitor, screenshots keep working) | `none` |
| `FLUORO_OCR_LANGS` | Tesseract languages joined with `+`: the Image's language decides the text on screen (`eng+ita` for an Italian Image) | `eng` |
| `FLUORO_TESSDATA` | Directory of the `*.traineddata` files (then `TESSDATA_PREFIX`, then Tesseract's own). `apt install tesseract-ocr-ita` or download `<lang>.traineddata` from `tesseract-ocr/tessdata_fast` | unset |

`FLUORO_VM_OUT_DIR`, `FLUORO_OVMF_*` as above. Artifacts per firmware in `<out>/windows-<fw>/` (`<out>/windows-stock-<fw>/` for the stock-installer control): `step-NN-<Screen>.png` for every distinct Setup page reached, `<fw>-last-frame.png`, serial and QEMU logs.

## How the verdict is decided

Windows PE has no serial console and Setup writes nothing to the Drive, so the screen is the only signal: each changed frame is read with Tesseract (at twice its size: Setup's text is too small at 1280x800) and classified (`classify_setup_text`, unit-tested in the default `cargo test`, English and Italian):

1. **Left the firmware**: two consecutive frames unlike anything the empty-Drive control showed (same rule as Linux). Otherwise the test fails as "never left the firmware's own screens".
2. **Setup reached** (ticket box 1): a frame reads as a Setup page (`Windows Setup`, `Language to install`, product key, edition, ...). Otherwise "Windows Setup never showed up" with the last screen.
3. **Past the check** (box 2): a frame reads as a page Setup only reaches after the requirements passed: the licence terms, the install type, `Where do you want to install Windows` / `Select location to install`. **Not** the product key or the edition page: Windows 11 24H2 and later (checked on build 26300) run the check when Next is pressed on the edition page ("Checking your PC"), so those pages are shown on a stock Image too. A frame reading `This PC can't run Windows 11` / `doesn't meet the minimum system requirements` / `The PC must support TPM 2.0` fails the test at once, with its screenshot; for the stock control it is the expected result. BIOS adds the Secure Boot requirement, which `BypassSecureBootCheck` covers.

The driver types keys through the QEMU monitor to move Setup along: a space every 6 s until Setup is recognised (answers a possible "Press any key to boot"), then, each time the same page sits unchanged for 6 s, the next key of the page's set: Enter (the default button: "Next", "Avanti", ...), `alt-a`, `alt-n`; on the "I agree everything will be deleted" page (24H2+) `tab`, `spc`, `ret` (Next stays disabled until the checkbox is ticked); on the product key page `tab`, `ret` ("I don't have a product key" is a link); on the disk page `ret`, `down`, `ret`, `up` (the list may start on the USB Drive). Never `alt-i`: it is "Indietro" (Back) in Italian. Every key sent is logged (`key: ret`).

**Checked against** Windows 11 build 26300 (Insider, newer than 24H2), Italian x64: the stock Image goes language, keyboard, setup option (with the checkbox), product key, "I don't have a product key", edition, "Sto controllando il PC", then "Questo PC non soddisfa attualmente i requisiti di sistema di Windows 11: Il PC deve supportare TPM 2.0 / l'avvio protetto" (UEFI). With the requirements Customization Setup bypasses the check and shows the disk page (UEFI and BIOS): `Autounattend.xml` at the root of the Windows Setup image (WIM index 2) of `sources/boot.wim` is where WinPE reads the `windowsPE` pass (the bypass) from; a Customization without that pass puts `sources/$OEM$/$$/Panther/unattend.xml` on the media instead, which Setup copies to `%WINDIR%\Panther` for the later passes (ticket 11). Windows 10 and 11 22H2 Images and English Setup are not checked (the English text table is the same as before: unit-tested, never seen on screen).

## Full unattended installation (opt-in, hours)

Two more tests, `a_customized_windows_install_completes_unattended_under_uefi` and `..._under_legacy_bios`, flash the Image with the **full Customization** (requirements, no online account, no privacy questions, no BitLocker, the local account `fluorotest`, regional settings en-US / US keyboard / Pacific time: different from an Italian Image), attach it as USB next to an empty 64 GB sparse SATA disk (no TPM, no network), let Setup install and reboot by itself until the desktop shows, shut the guest down with ACPI and inspect the target disk **offline, without root** with libguestfs (`guestfish`) and `hivexregedit` (`apt install libguestfs-tools libhivex-bin`; on Debian/Ubuntu libguestfs needs a readable kernel for a non-root user: `sudo chmod 0644 /boot/vmlinuz-*`): the account is in the SAM, `Panther\unattend.xml` names it, the time zone and system locale are the Customization's, `BypassNRO` and `PreventDeviceEncryption` are set. No page of the install may ask for a network or a Microsoft account: that check is best effort (the screen is read with OCR at most every 4 s, and only when it changed, so a page that flashes by can be missed); the registry assertions are the authoritative ones. Windows must also power off cleanly on the ACPI request, otherwise the hives may be dirty and the test fails before inspecting them.

```bash
FLUORO_TEST_WINDOWS_IMAGE=/path/to/Win11_x64.iso FLUORO_TEST_WINDOWS_FULL_INSTALL=1 \
  FLUORO_VM_OUT_DIR=$HOME/.cache/fluoro-vm TMPDIR=$HOME/.cache/fluoro-vm/tmp \
  cargo test -p fluoro-core --test vm_boot -- --ignored --nocapture a_customized_windows_install --test-threads=1
```

`FLUORO_VM_INSTALL_TIMEOUT_SECS` (default 3600) bounds the wait for the desktop. They are never part of any default run: 30 to 60 minutes each and up to ~25 GB of disk under `FLUORO_VM_OUT_DIR` while one runs (the 64 GB target disk is sparse, Windows writes about 15 GB, the flashed Drive about 8 GB). After a successful run the disk images are deleted and only screenshots, logs and `hives/` (a few MB) stay; after a failed one they stay for debugging, and the whole out directory can be deleted at any time. Artifacts in `<out>/windows-install-<fw>/`: `step-NNN.png` for every distinct page, `last-frame.png`, `hives/` (the registry hives and `unattend.xml` copied off the target disk).
