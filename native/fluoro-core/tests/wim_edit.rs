//! Seam A: editing and converting WIM files through the core's public API (wimlib).

mod common;

use std::fs;
use std::path::Path;

use common::{noise, temp_dir};
use fluoro_core::wim::{
    add_file, export_esd_to_wim, export_esd_to_wim_with_progress, split_wim, Images, Wim,
    WimCompression, WimEditError,
};

/// A WIM with `images` images, each holding `file.bin` (different per image) and a nested file.
fn build_wim(dir: &Path, name: &str, images: u8, solid: bool) -> std::path::PathBuf {
    let mut wim = Wim::create(if solid {
        WimCompression::Lzms
    } else {
        WimCompression::Lzx
    })
    .unwrap();
    for n in 1..=images {
        let tree = dir.join(format!("tree{n}"));
        fs::create_dir_all(tree.join("sources")).unwrap();
        fs::write(tree.join("file.bin"), noise(50_000, n)).unwrap();
        fs::write(tree.join("sources").join("setup.txt"), format!("setup {n}")).unwrap();
        let index = wim.add_empty_image(&format!("Image {n}")).unwrap();
        assert_eq!(index, n as u32);
        wim.add_path(index, &tree, "\\").unwrap();
    }
    let path = dir.join(name);
    if solid {
        wim.write_solid(&path).unwrap();
    } else {
        wim.write(&path).unwrap();
    }

    path
}

#[test]
fn a_file_is_added_to_one_image_only() {
    let dir = temp_dir("wim-edit-one");
    let path = build_wim(&dir, "boot.wim", 2, false);

    add_file(&path, Images::One(2), "\\unattend.xml", b"<unattend/>").unwrap();

    let wim = Wim::open(&path, false).unwrap();
    assert_eq!(wim.image_count().unwrap(), 2);
    assert_eq!(wim.read_file(2, "\\unattend.xml").unwrap(), b"<unattend/>");
    assert!(wim.read_file(1, "\\unattend.xml").is_err());
    // What was there is untouched.
    assert_eq!(wim.read_file(2, "\\file.bin").unwrap(), noise(50_000, 2));
    assert_eq!(wim.read_file(1, "\\file.bin").unwrap(), noise(50_000, 1));
    assert_eq!(
        wim.read_file(2, "\\sources\\setup.txt").unwrap(),
        b"setup 2"
    );
}

#[test]
fn a_file_is_added_to_every_image_and_replaced_when_added_again() {
    let dir = temp_dir("wim-edit-all");
    let path = build_wim(&dir, "boot.wim", 2, false);

    add_file(&path, Images::All, "\\Windows\\unattend.xml", b"first").unwrap();
    add_file(&path, Images::All, "\\Windows\\unattend.xml", b"second").unwrap();

    let wim = Wim::open(&path, false).unwrap();
    for image in 1..=2 {
        assert_eq!(
            wim.read_file(image, "\\Windows\\unattend.xml").unwrap(),
            b"second"
        );
    }
}

#[test]
fn an_edited_wim_can_still_be_split() {
    let dir = temp_dir("wim-edit-split");
    let path = build_wim(&dir, "install.wim", 2, false);
    add_file(&path, Images::All, "\\unattend.xml", b"<unattend/>").unwrap();

    let mut source = fs::File::open(&path).unwrap();
    let parts = split_wim(
        &mut source,
        80_000,
        &mut |_, _, _| Ok(Vec::<u8>::new()),
        &mut |_, _| {},
        &|| false,
    )
    .unwrap();

    assert!(parts > 1, "{parts} parts");
}

#[test]
fn an_esd_is_converted_to_a_plain_wim_with_every_image() {
    let dir = temp_dir("wim-edit-esd");
    let esd = build_wim(&dir, "install.esd", 3, true);
    let wim_path = dir.join("converted.wim");

    export_esd_to_wim(&esd, &wim_path).unwrap();

    let wim = Wim::open(&wim_path, false).unwrap();
    assert_eq!(wim.image_count().unwrap(), 3);
    for image in 1..=3u8 {
        assert_eq!(
            wim.read_file(image as u32, "\\file.bin").unwrap(),
            noise(50_000, image)
        );
    }
    // A plain WIM is something the splitter accepts; an ESD is not.
    let mut esd_file = fs::File::open(&esd).unwrap();
    assert!(split_wim(
        &mut esd_file,
        1 << 30,
        &mut |_, _, _| Ok(Vec::<u8>::new()),
        &mut |_, _| {},
        &|| false
    )
    .is_err());
    let mut wim_file = fs::File::open(&wim_path).unwrap();
    assert!(split_wim(
        &mut wim_file,
        1 << 30,
        &mut |_, _, _| Ok(Vec::<u8>::new()),
        &mut |_, _| {},
        &|| false
    )
    .is_ok());
}

#[test]
fn a_file_that_is_not_a_wim_is_refused() {
    let dir = temp_dir("wim-edit-bad");
    let path = dir.join("junk.wim");
    fs::write(&path, noise(4096, 9)).unwrap();

    assert!(matches!(
        Wim::open(&path, false),
        Err(WimEditError::Wimlib { .. })
    ));
    assert!(matches!(
        add_file(&dir.join("missing.wim"), Images::All, "\\a", b"x"),
        Err(WimEditError::Wimlib { .. })
    ));
}

#[test]
fn a_missing_image_is_reported() {
    let dir = temp_dir("wim-edit-image");
    let path = build_wim(&dir, "boot.wim", 1, false);

    assert!(matches!(
        add_file(&path, Images::One(5), "\\a", b"x"),
        Err(WimEditError::NoSuchImage(5))
    ));
}

#[test]
fn converting_an_esd_reports_progress_up_to_its_total() {
    let dir = temp_dir("wim-esd-progress");
    let esd = build_wim(&dir, "install.esd", 2, true);
    let mut reports = Vec::new();

    export_esd_to_wim_with_progress(&esd, &dir.join("install.wim"), &mut |done, total| {
        reports.push((done, total));
        true
    })
    .unwrap();

    assert!(!reports.is_empty());
    assert!(reports.windows(2).all(|w| w[0].0 <= w[1].0), "{reports:?}");
    let last = reports.last().unwrap();
    assert_eq!(last.0, last.1);
    assert!(last.1 >= 100_000, "{last:?}");
}

#[test]
fn stopping_a_conversion_cancels_it_and_leaves_no_output() {
    let dir = temp_dir("wim-esd-cancel");
    let esd = build_wim(&dir, "install.esd", 2, true);
    let out = dir.join("install.wim");

    let result = export_esd_to_wim_with_progress(&esd, &out, &mut |_, _| false);

    assert!(matches!(result, Err(WimEditError::Cancelled)), "{result:?}");
    assert!(!out.exists());
}
