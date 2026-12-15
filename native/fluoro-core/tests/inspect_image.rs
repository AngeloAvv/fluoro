mod common;

use common::*;
use fluoro_core::{inspect_image, ImageKind, InspectError};

#[test]
fn windows_installer_is_recognised_with_label_and_install_image() {
    let dir = temp_dir("win");
    let path = write_fixture(&dir, "win.iso", &windows_iso());

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.kind, ImageKind::WindowsInstaller);
    assert_eq!(
        info.volume_label.as_deref(),
        Some("CCCOMA_X64FRE_EN-US_DV9")
    );
    assert_eq!(info.size_bytes, windows_iso().len() as u64);
    let install = info.install_image.unwrap();
    assert_eq!(install.path, "sources/install.esd");
    assert_eq!(install.size_bytes, 4_000_000_000);
}

#[test]
fn iso_with_mbr_hybrid_boot_record_is_hybrid_linux() {
    let dir = temp_dir("lin");
    let path = write_fixture(&dir, "linux.iso", &linux_hybrid_iso());

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.kind, ImageKind::HybridLinux);
    assert_eq!(info.volume_label.as_deref(), Some("UBUNTU_24_04"));
    assert!(info.install_image.is_none());
}

#[test]
fn plain_non_hybrid_iso_is_unknown() {
    let dir = temp_dir("plain");
    let path = write_fixture(&dir, "plain.iso", &plain_iso());

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.kind, ImageKind::Unknown);
    assert_eq!(info.volume_label.as_deref(), Some("DATA_DISC"));
}

#[test]
fn non_image_file_is_rejected() {
    let dir = temp_dir("junk");
    let path = write_fixture(&dir, "notes.txt", b"hello, I am not a disk image");

    assert!(matches!(
        inspect_image(&path),
        Err(InspectError::NotAnImage)
    ));
}

#[test]
fn empty_file_is_rejected() {
    let dir = temp_dir("empty");
    let path = write_fixture(&dir, "empty.iso", b"");

    assert!(matches!(
        inspect_image(&path),
        Err(InspectError::NotAnImage)
    ));
}

#[test]
fn missing_file_is_unreadable() {
    let dir = temp_dir("missing");

    assert!(matches!(
        inspect_image(&dir.join("nope.iso")),
        Err(InspectError::Unreadable(_))
    ));
}
