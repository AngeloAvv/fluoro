# fluoro-wim-sys

Raw bindings to **wimlib 1.14.4**, vendored in `vendor/wimlib` and compiled statically by
`build.rs` (no system library, no `ntfs-3g`, no FUSE). The safe wrapper is `fluoro_core::wim`
(`Wim`, `add_file`, `export_esd_to_wim`).

- **License:** wimlib's library is LGPL-3.0-or-later (also available as GPL-3.0-or-later),
  compatible with Fluoro's GPLv3 (ADR 0001). The unmodified license texts are in
  `vendor/wimlib/COPYING*`. Binaries ship with Fluoro's corresponding source, which includes
  this directory.
- **What is vendored:** `src/` and `include/` of the release tarball (not its programs, tests
  or docs). The NTFS-3G sources are left out; their header is kept because wimlib includes it.
- **Updating:** replace `vendor/wimlib/{src,include}` with the new release, then check the
  source list in `build.rs` against `libwim_la_SOURCES` in the release's `Makefile.am` and the
  `HAVE_*` list in `config_header` against what `./configure` reports.
- **Windows:** `build.rs` compiles wimlib's Win32 backend with the MinGW flags of its
  `configure.ac`, with clang from [llvm-mingw](https://github.com/mstorsjo/llvm-mingw) for the
  `x86_64-pc-windows-gnullvm` and `aarch64-pc-windows-gnullvm` targets (see `/.cargo/config.toml`).
  wimlib is written for MinGW headers: it does not build with MSVC (upstream does not support it
  either). The resulting DLL imports only Windows system DLLs.
- **Type-checking another target** without its C compiler (clippy for Windows from Linux):
  set `FLUORO_WIM_SYS_SKIP_BUILD=1`; the C code is then not built, so nothing links.
