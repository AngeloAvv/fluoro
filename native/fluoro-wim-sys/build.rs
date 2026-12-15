//! Compiles the vendored wimlib (`vendor/wimlib`, release 1.14.4) into a static library.
//!
//! wimlib is built the way its own `configure --without-ntfs-3g --without-fuse` would: no
//! system library is needed (its XML, SHA-1 and compression code is its own), only a C99
//! compiler with GNU extensions (gcc or clang). On Windows that is clang from llvm-mingw, for the
//! `*-pc-windows-gnullvm` targets: wimlib is written for MinGW headers and does not build with MSVC.
//! `config.h` is written here from the target instead of by autoconf.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// The sources wimlib needs on every platform, as listed in its `Makefile.am`.
const COMMON: &[&str] = &[
    "add_image",
    "avl_tree",
    "blob_table",
    "compress",
    "compress_common",
    "compress_parallel",
    "compress_serial",
    "cpu_features",
    "decompress",
    "decompress_common",
    "delete_image",
    "dentry",
    "divsufsort",
    "encoding",
    "error",
    "export_image",
    "extract",
    "file_io",
    "header",
    "inode",
    "inode_fixup",
    "inode_table",
    "integrity",
    "iterate_dir",
    "join",
    "lcpit_matchfinder",
    "lzms_common",
    "lzms_compress",
    "lzms_decompress",
    "lzx_common",
    "lzx_compress",
    "lzx_decompress",
    "metadata_resource",
    "mount_image",
    "pathlist",
    "paths",
    "pattern",
    "progress",
    "reference",
    "registry",
    "reparse",
    "resource",
    "scan",
    "security",
    "sha1",
    "solid",
    "split",
    "tagged_items",
    "template",
    "textfile",
    "threads",
    "timestamp",
    "update_image",
    "util",
    "verify",
    "wim",
    "write",
    "xml",
    "xml_windows",
    "xmlproc",
    "xpress_compress",
    "xpress_decompress",
];
const UNIX: &[&str] = &["unix_apply", "unix_capture"];
const WINDOWS: &[&str] = &[
    "wimboot",
    "win32_common",
    "win32_apply",
    "win32_capture",
    "win32_replacements",
    "win32_vss",
];

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=vendor");
    // Type-checking a cross target (clippy, `cargo check`) never links: the C compiler of that
    // target may not be installed, so the compilation can be skipped explicitly.
    println!("cargo:rerun-if-env-changed=FLUORO_WIM_SYS_SKIP_BUILD");
    if env::var_os("FLUORO_WIM_SYS_SKIP_BUILD").is_some() {
        return;
    }

    let os = env::var("CARGO_CFG_TARGET_OS").expect("cargo sets the target os");
    let windows = os == "windows";
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("cargo sets OUT_DIR"));
    let vendor = Path::new("vendor/wimlib");

    fs::write(out.join("config.h"), config_header(&os)).expect("write config.h");

    let mut build = cc::Build::new();
    build
        .include(&out)
        .include(vendor.join("include"))
        .define("HAVE_CONFIG_H", None)
        .define("BUILDING_WIMLIB", None)
        .define("_LARGEFILE_SOURCE", None)
        .define("_FILE_OFFSET_BITS", "64")
        .define("_GNU_SOURCE", None)
        .flag_if_supported("-std=gnu99")
        .flag_if_supported("-fno-common")
        .flag_if_supported("-Wno-pointer-sign")
        .warnings(false)
        .extra_warnings(false);
    if windows {
        for define in [
            "_POSIX",
            "_POSIX_THREAD_SAFE_FUNCTIONS",
            "UNICODE",
            "_UNICODE",
            "_CRT_NON_CONFORMING_SWPRINTFS",
            "__MINGW_USE_VC2005_COMPAT",
        ] {
            build.define(define, None);
        }
        build.define("_WIN32_WINNT", "0x0600");
        build
            .flag_if_supported("-municode")
            .flag_if_supported("-mno-ms-bitfields")
            .flag_if_supported("-Wno-error=incompatible-pointer-types");
        check_stat_layout(&out);
    } else {
        build.flag_if_supported("-fvisibility=hidden");
    }

    let platform = if windows { WINDOWS } else { UNIX };
    for name in COMMON.iter().chain(platform) {
        build.file(vendor.join("src").join(format!("{name}.c")));
    }
    build.compile("wim");

    if windows {
        println!("cargo:rustc-link-lib=ntdll");
        println!("cargo:rustc-link-lib=advapi32");
    } else {
        println!("cargo:rustc-link-lib=pthread");
    }
}

/// wimlib hands a `struct stat` to the CRT's `_wstat64`, which writes a `struct _stat64`. Recent
/// clang rejects the nominal mismatch; this proves the two have the same size so that silencing
/// it is safe, and fails the build if a toolchain ever makes them differ.
fn check_stat_layout(out: &Path) {
    let source = out.join("stat_layout.c");
    fs::write(
        &source,
        "#include <sys/types.h>\n#include <sys/stat.h>\n_Static_assert(sizeof(struct stat) == sizeof(struct _stat64), \"struct stat and struct _stat64 differ\");\n",
    )
    .expect("write stat_layout.c");
    cc::Build::new()
        .file(&source)
        .define("_FILE_OFFSET_BITS", "64")
        .define("__MINGW_USE_VC2005_COMPAT", None)
        .cargo_metadata(false)
        .try_compile("stat_layout_check")
        .expect("struct stat and struct _stat64 must have the same layout for wimlib");
}

/// What `configure` would have detected, per target.
fn config_header(os: &str) -> String {
    let mut defines = vec![
        "HAVE_ERRNO_H",
        "HAVE_STDARG_H",
        "HAVE_STDDEF_H",
        "HAVE_STDINT_H",
        "HAVE_STDIO_H",
        "HAVE_STDLIB_H",
        "HAVE_STRING_H",
        "HAVE_SYS_STAT_H",
        "HAVE_SYS_TYPES_H",
        "HAVE_TIME_H",
        "HAVE_UTIME_H",
    ];
    match os {
        "windows" => {}
        "linux" | "android" => defines.extend([
            "HAVE_ALLOCA_H",
            "HAVE_BYTESWAP_H",
            "HAVE_ENDIAN_H",
            "HAVE_FDOPENDIR",
            "HAVE_FLOCK",
            "HAVE_FSETXATTR",
            "HAVE_FSTATAT",
            "HAVE_FUTIMENS",
            "HAVE_LGETXATTR",
            "HAVE_LLISTXATTR",
            "HAVE_LSETXATTR",
            "HAVE_MEMPCPY",
            "HAVE_OPENAT",
            "HAVE_POSIX_FALLOCATE",
            "HAVE_PTHREAD",
            "HAVE_PTHREAD_PRIO_INHERIT",
            "HAVE_READLINKAT",
            "HAVE_STAT_NANOSECOND_PRECISION",
            "HAVE_SYS_FILE_H",
            "HAVE_SYS_XATTR_H",
            "HAVE_UTIMENSAT",
            "HAVE_UNISTD_H",
        ]),
        // macOS and the BSDs: the portable subset (no xattr, fallocate or mempcpy).
        _ => defines.extend([
            "HAVE_ALLOCA_H",
            "HAVE_FDOPENDIR",
            "HAVE_FLOCK",
            "HAVE_FSTATAT",
            "HAVE_FUTIMENS",
            "HAVE_OPENAT",
            "HAVE_PTHREAD",
            "HAVE_READLINKAT",
            "HAVE_SYS_FILE_H",
            "HAVE_UTIMENSAT",
            "HAVE_UNISTD_H",
        ]),
    }
    let mut header = String::from("/* Written by fluoro-wim-sys/build.rs */\n");
    for define in defines {
        header.push_str(&format!("#define {define} 1\n"));
    }
    header.push_str("#define PACKAGE_NAME \"wimlib\"\n#define PACKAGE_VERSION \"1.14.4\"\n#define PACKAGE_BUGREPORT \"https://github.com/AngeloAvv/fluoro/issues\"\n");

    header
}
