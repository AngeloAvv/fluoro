mod common;

use common::*;
use fluoro_ffi::*;
use std::ffi::{CStr, CString};
use std::ptr;

fn inspect(path: &std::path::Path) -> (i32, FluoroImageInfo) {
    let c = CString::new(path.to_str().unwrap()).unwrap();
    let mut info = FluoroImageInfo::default();
    let status = unsafe { fluoro_inspect_image(c.as_ptr(), &mut info) };
    (status, info)
}

#[test]
fn inspecting_a_windows_installer_fills_the_struct_and_frees_cleanly() {
    let dir = temp_dir("ffi-win");
    let path = write_fixture(&dir, "win.iso", &windows_iso());

    let (status, mut info) = inspect(&path);

    assert_eq!(status, FLUORO_STATUS_OK);
    assert_eq!(info.kind, FLUORO_IMAGE_KIND_WINDOWS_INSTALLER);
    assert_eq!(info.size_bytes, windows_iso().len() as u64);
    let label = unsafe { CStr::from_ptr(info.volume_label) }
        .to_str()
        .unwrap();
    assert_eq!(label, "CCCOMA_X64FRE_EN-US_DV9");
    let install = unsafe { CStr::from_ptr(info.install_image_path) }
        .to_str()
        .unwrap();
    assert_eq!(install, "sources/install.esd");
    assert_eq!(info.install_image_size_bytes, 4_000_000_000);
    unsafe { fluoro_image_info_free(&mut info) };
    assert!(info.volume_label.is_null());
}

#[test]
fn errors_are_reported_as_status_codes() {
    let dir = temp_dir("ffi-err");
    let junk = write_fixture(&dir, "junk.txt", b"nope");

    assert_eq!(inspect(&junk).0, FLUORO_STATUS_NOT_AN_IMAGE);
    assert_eq!(
        inspect(&dir.join("missing.iso")).0,
        FLUORO_STATUS_UNREADABLE
    );
}

#[test]
fn null_arguments_are_rejected_without_crashing() {
    let mut info = FluoroImageInfo::default();
    unsafe {
        assert_eq!(
            fluoro_inspect_image(ptr::null(), &mut info),
            FLUORO_STATUS_INVALID_ARGUMENT
        );
        let c = CString::new("x").unwrap();
        assert_eq!(
            fluoro_inspect_image(c.as_ptr(), ptr::null_mut()),
            FLUORO_STATUS_INVALID_ARGUMENT
        );
        fluoro_image_info_free(ptr::null_mut());
    }
}

#[test]
fn listing_drives_without_an_out_pointer_is_an_invalid_argument() {
    assert_eq!(
        unsafe { fluoro_list_drives(ptr::null_mut()) },
        FLUORO_STATUS_INVALID_ARGUMENT
    );
}

#[test]
fn listing_drives_either_succeeds_or_reports_the_service_unavailable() {
    let mut list = FluoroDriveList::default();

    let status = unsafe { fluoro_list_drives(&mut list) };

    assert!(status == FLUORO_STATUS_OK || status == FLUORO_STATUS_DRIVES_UNAVAILABLE);
    unsafe { fluoro_drive_list_free(&mut list) };
}
