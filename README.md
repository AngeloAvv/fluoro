<div align="center">

# 💧 Fluoro

**Flash any operating system image to a USB drive, from any operating system.**

[![Pipeline](https://github.com/AngeloAvv/fluoro/actions/workflows/default.yml/badge.svg)](https://github.com/AngeloAvv/fluoro/actions/workflows/default.yml)
[![License: GPL v3](https://img.shields.io/badge/license-GPLv3-blue.svg)](LICENSE)
[![Flutter](https://img.shields.io/badge/Flutter-desktop-02569B?logo=flutter&logoColor=white)](https://flutter.dev)
[![Rust](https://img.shields.io/badge/Rust-core-orange?logo=rust&logoColor=white)](https://www.rust-lang.org)
[![Star on GitHub](https://img.shields.io/github/stars/AngeloAvv/fluoro.svg?style=flat&logo=github&colorB=deeppink&label=stars)](https://github.com/AngeloAvv/fluoro)
[![Sponsor](https://img.shields.io/static/v1?label=Sponsor&message=%E2%9D%A4&logo=GitHub&color=%23fe8e86)](https://github.com/sponsors/AngeloAvv)

</div>

## ✨ Why Fluoro?

Making a bootable USB drive should not depend on the computer you happen to be sitting at.

Today the good tools are tied to one platform: some only run on Windows, some only know how to write a Linux image, and
the ones that run everywhere cannot prepare a Windows installer properly. Fluoro exists to close that gap: **one app,
the same flow, on every desktop OS, for any image you throw at it** 🚀

- 🐧 Download a Linux ISO on **Windows** and flash it.
- 🪟 Download a Windows ISO on **Linux** and flash it, with the installer tweaks you want.
- 🧭 Same four steps everywhere: **Image → Customization → Drive → Flash**.

## 🎯 Features

- 📀 **Smart image detection**: Fluoro looks inside the image and picks the right way to write it.
  - 🐧 **Hybrid Linux images** are copied byte for byte (`Raw`), so they boot wherever the image does.
  - 🪟 **Windows installers** are `Extract`ed onto a freshly formatted FAT32 drive, with the boot records legacy BIOS machines need.
- 🗜️ **Compressed images** (`xz`, `gzip`, `zstd`, `bzip2`) are decompressed on the fly: no need to unpack them first.
- ✅ **Verification**: read the drive back after a `Raw` flash and compare it with the image.
- 🛠️ **Windows customization** (for Windows installers):
  - 🚫 skip the TPM 2.0, Secure Boot and RAM requirements check,
  - 👤 no online Microsoft account required, or create a local account right away,
  - 🔒 skip the privacy questions and keep BitLocker from turning itself on,
  - 🌍 reuse your language, keyboard and time zone.
- 🛡️ **Safe by design**: the system disk can never be flashed, a flash asks for confirmation before erasing anything, and it
  can be cancelled at any time.
- 🔐 **No root, no elevated app**: on Linux the system hands Fluoro a writable drive only after you authorize it; on
  Windows only a tiny one-shot helper is elevated (UAC), exactly when you press Flash.
- 🎨 **Native-feeling UI** in light and dark, available in English, Italian, German, French and Spanish.

## 🖥️ Platforms

| Platform | Status |
|---|---|
| 🐧 Linux (x64, arm64) | ✅ `.deb` and AppImage |
| 🪟 Windows (x64) | ✅ installer and portable zip |
| 🪟 Windows (arm64) | 🔜 waiting for a Flutter SDK for Windows arm64 hosts |
| 🍎 macOS | 🔜 planned right after 0.1.0 |

## 📦 Install

Grab the package for your system from the [**Releases**](https://github.com/AngeloAvv/fluoro/releases) page.

- 🐧 **Debian / Ubuntu**: `sudo apt install ./fluoro_<version>-1_amd64.deb`
- 🐧 **Other distributions**: make the `.AppImage` executable and run it. It needs GTK 3, `udisks2` and `polkit`, which
  every desktop distribution already ships.
- 🪟 **Windows**: run the installer (it installs per user by default) or unpack the portable zip.

Every package ships with the license and a pointer to the exact source it was built from, and every release has a
`SHA256SUMS.txt` to check your download.

## 🏗️ How it's built

Fluoro is a **Flutter** desktop app on top of a **Rust** core:

```text
Flutter UI (fluent_ui)  ──  dart:ffi  ──▶  fluoro-ffi  ──▶  fluoro-core
 pages · blocs · repositories              small C ABI       images, drives,
                                                             flashing, verification,
                                                             Windows customization
```

- 🦀 `native/fluoro-core`: everything about images, drives, flashing, verification and customization. OS-specific code
  (udisks2, Windows APIs) sits behind interfaces, so the whole flash engine is tested against file-backed drives.
- 🔌 `native/fluoro-ffi`: a thin, stable C ABI. The header is generated with cbindgen and the Dart bindings with ffigen;
  the native library is built by Flutter build hooks.
- 🪟 `native/fluoro-helper`: the Windows-only, one-shot, elevated helper.
- 📚 `native/fluoro-wim-sys`: [wimlib](https://wimlib.net) (LGPL-3.0-or-later), vendored and built statically, used to
  edit and convert WIM files.

## 🛠️ Building from source

### Requirements

- [fvm](https://fvm.app) (the Flutter version is pinned in `.fvmrc`)
- A recent stable [Rust](https://rustup.rs) toolchain (`cargo` must be on your `PATH`)
- `libclang` (for ffigen)
- Linux only: `clang cmake ninja-build pkg-config libgtk-3-dev liblzma-dev`
- Windows only: Visual Studio with the C++ desktop workload (for the Flutter runner), plus
  [llvm-mingw](https://github.com/mstorsjo/llvm-mingw) on your `PATH` and the Rust target
  `rustup target add x86_64-pc-windows-gnullvm` (or `aarch64-pc-windows-gnullvm`): the native code is built with the MinGW
  flavour of LLVM because wimlib does not build with MSVC

### Run it

```bash
fvm install
fvm flutter pub get
tool/generate_ffi.sh                                         # C header (cbindgen) + Dart bindings (ffigen)
fvm dart run build_runner build --delete-conflicting-outputs # freezed, auto_route, l10n, mocks…
fvm flutter run -d linux                                     # or -d windows
```

Generated files are never committed. Rerun `tool/generate_ffi.sh` after changing the C ABI, and `build_runner` (or
`build_runner watch` while developing) after changing a model, a state or a route.

### Check it

```bash
fvm flutter analyze && fvm dart analyze --fatal-infos
fvm flutter test
(cd native && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo deny check && cargo test)
```

The Rust workspace also has an opt-in suite that flashes a real image and boots it in QEMU (UEFI and legacy BIOS). See
[`native/tests/vm_boot`](native/tests/vm_boot/README.md).

### Package it

`tool/package/` builds the `.deb`, the AppImage, the Windows zip and installer, and the source archive. Flutter cannot
cross-build desktop apps, so each package is built on a machine of its own OS and architecture. This is exactly what the
release workflow does on every `v*` tag.

## 🤝 Contributing

Issues and pull requests are welcome. Please make sure analysis, tests and the native checks above are green before
opening a PR.

If Fluoro saved you a trip to another computer, a ⭐ or a [sponsorship](https://github.com/sponsors/AngeloAvv) is the
best way to say thanks.

## 📄 License

Fluoro is free software, available under the **GNU General Public License v3.0**. See [LICENSE](LICENSE) for the full
text. Third-party components keep their own licenses; every dependency is GPLv3-compatible.
