//! Seam A: Image inspection over UDF, where Windows installers keep files over 4 GiB.

mod common;

use common::*;
use fluoro_core::{inspect_image, ImageKind};

fn windows_udf(install_name: &'static str, install_size: u64) -> ImageSpec {
    ImageSpec {
        label: "CCCOMA_X64FRE_EN-US_DV9",
        udf: true,
        hybrid: false,
        root: vec![
            file("bootmgr", b"boot manager"),
            Node::Dir(
                "efi",
                vec![Node::Dir("boot", vec![file("bootx64.efi", b"efi")])],
            ),
            Node::Dir(
                "sources",
                vec![
                    file("boot.wim", b"boot"),
                    phantom(install_name, install_size),
                ],
            ),
        ],
    }
}

#[test]
fn an_install_wim_over_4_gib_is_sized_from_udf_not_truncated_by_iso_9660() {
    let dir = temp_dir("udf-big");
    let five_gib = 5 * (1u64 << 30) + 12_345;
    let path = write_fixture(
        &dir,
        "win.iso",
        &build_image(&windows_udf("install.wim", five_gib)),
    );

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.kind, ImageKind::WindowsInstaller);
    let install = info.install_image.unwrap();
    assert_eq!(install.path, "sources/install.wim");
    assert_eq!(install.size_bytes, five_gib);
    assert_eq!(
        info.volume_label.as_deref(),
        Some("CCCOMA_X64FRE_EN-US_DV9")
    );
}

#[test]
fn a_udf_only_image_is_recognised_with_its_volume_label() {
    let dir = temp_dir("udf-only");
    let mut image = build_image(&windows_udf("install.esd", 3_000_000_000));
    // Erase the ISO 9660 volume descriptor: only UDF is left.
    image[16 * 2048..17 * 2048].fill(0);
    let path = write_fixture(&dir, "udf.iso", &image);

    let info = inspect_image(&path).unwrap();

    assert_eq!(info.kind, ImageKind::WindowsInstaller);
    assert_eq!(info.install_image.unwrap().size_bytes, 3_000_000_000);
    assert_eq!(
        info.volume_label.as_deref(),
        Some("CCCOMA_X64FRE_EN-US_DV9")
    );
}
