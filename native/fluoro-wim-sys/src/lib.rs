//! Raw declarations for the part of wimlib 1.14.4 that Fluoro uses. The safe wrapper is
//! `fluoro_core::wim`; nothing else should call these.
#![allow(non_camel_case_types)]

use std::os::raw::{c_int, c_uint};

/// `wimlib_tchar`: UTF-16 on Windows, UTF-8 bytes elsewhere.
#[cfg(windows)]
pub type wimlib_tchar = u16;
#[cfg(not(windows))]
pub type wimlib_tchar = std::os::raw::c_char;

/// An opened or new WIM, opaque.
#[repr(C)]
pub struct WIMStruct {
    _private: [u8; 0],
}

pub const WIMLIB_ERR_SUCCESS: c_int = 0;
pub const WIMLIB_ERR_NOT_A_WIM_FILE: c_int = 43;
pub const WIMLIB_ERR_INVALID_IMAGE: c_int = 18;
pub const WIMLIB_ERR_PATH_DOES_NOT_EXIST: c_int = 49;
pub const WIMLIB_ERR_WRITE: c_int = 72;

pub const WIMLIB_COMPRESSION_TYPE_NONE: c_int = 0;
pub const WIMLIB_COMPRESSION_TYPE_XPRESS: c_int = 1;
pub const WIMLIB_COMPRESSION_TYPE_LZX: c_int = 2;
pub const WIMLIB_COMPRESSION_TYPE_LZMS: c_int = 3;

pub const WIMLIB_NO_IMAGE: c_int = 0;
pub const WIMLIB_ALL_IMAGES: c_int = -1;

pub const WIMLIB_OPEN_FLAG_WRITE_ACCESS: c_int = 0x4;
pub const WIMLIB_WRITE_FLAG_RECOMPRESS: c_int = 0x10;
pub const WIMLIB_WRITE_FLAG_SOLID: c_int = 0x1000;
pub const WIMLIB_EXPORT_FLAG_GIFT: c_int = 0x8;

/// The leading fields of `struct wimlib_wim_info`, whose layout is fixed by the C header
/// (the trailing bit-fields and reserved words are folded into `flags` and `reserved`).
#[repr(C)]
#[derive(Debug, Default, Clone, Copy)]
pub struct wimlib_wim_info {
    pub guid: [u8; 16],
    pub image_count: u32,
    pub boot_index: u32,
    pub wim_version: u32,
    pub chunk_size: u32,
    pub part_number: u16,
    pub total_parts: u16,
    pub compression_type: i32,
    pub total_bytes: u64,
    /// The bit-fields (`has_integrity_table`, `is_readonly`, …).
    pub flags: u32,
    pub reserved: [u32; 9],
}

extern "C" {
    pub fn wimlib_global_init(init_flags: c_int) -> c_int;
    pub fn wimlib_set_print_errors(show_messages: bool);
    pub fn wimlib_get_error_string(code: c_int) -> *const wimlib_tchar;
    pub fn wimlib_open_wim(
        wim_file: *const wimlib_tchar,
        open_flags: c_int,
        wim_ret: *mut *mut WIMStruct,
    ) -> c_int;
    pub fn wimlib_create_new_wim(ctype: c_int, wim_ret: *mut *mut WIMStruct) -> c_int;
    pub fn wimlib_free(wim: *mut WIMStruct);
    pub fn wimlib_get_wim_info(wim: *mut WIMStruct, info: *mut wimlib_wim_info) -> c_int;
    pub fn wimlib_add_tree(
        wim: *mut WIMStruct,
        image: c_int,
        fs_source_path: *const wimlib_tchar,
        wim_target_path: *const wimlib_tchar,
        add_flags: c_int,
    ) -> c_int;
    pub fn wimlib_export_image(
        src_wim: *mut WIMStruct,
        src_image: c_int,
        dest_wim: *mut WIMStruct,
        dest_name: *const wimlib_tchar,
        dest_description: *const wimlib_tchar,
        export_flags: c_int,
    ) -> c_int;
    pub fn wimlib_overwrite(wim: *mut WIMStruct, write_flags: c_int, num_threads: c_uint) -> c_int;
    pub fn wimlib_write(
        wim: *mut WIMStruct,
        path: *const wimlib_tchar,
        image: c_int,
        write_flags: c_int,
        num_threads: c_uint,
    ) -> c_int;
}

pub const WIMLIB_EXTRACT_FLAG_NO_PRESERVE_DIR_STRUCTURE: c_int = 0x0020_0000;

extern "C" {
    pub fn wimlib_add_empty_image(
        wim: *mut WIMStruct,
        name: *const wimlib_tchar,
        new_idx_ret: *mut c_int,
    ) -> c_int;
    pub fn wimlib_extract_paths(
        wim: *mut WIMStruct,
        image: c_int,
        target: *const wimlib_tchar,
        paths: *const *const wimlib_tchar,
        num_paths: usize,
        extract_flags: c_int,
    ) -> c_int;
}

pub const WIMLIB_ERR_ABORTED_BY_PROGRESS: c_int = 76;

/// `enum wimlib_progress_msg`: only the message Fluoro listens to.
pub const WIMLIB_PROGRESS_MSG_WRITE_STREAMS: c_int = 12;

/// `enum wimlib_progress_status`: what a progress function returns.
pub const WIMLIB_PROGRESS_STATUS_CONTINUE: c_int = 0;
pub const WIMLIB_PROGRESS_STATUS_ABORT: c_int = 1;

/// `struct wimlib_progress_info_write_streams`, the member of `union wimlib_progress_info`
/// that comes with `WIMLIB_PROGRESS_MSG_WRITE_STREAMS`. Every other message is ignored, so the
/// union is only ever read as this struct, and only for that message.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct wimlib_progress_info_write_streams {
    pub total_bytes: u64,
    pub total_streams: u64,
    pub completed_bytes: u64,
    pub completed_streams: u64,
    pub num_threads: u32,
    pub compression_type: i32,
    pub total_parts: u32,
    pub completed_parts: u32,
    pub completed_compressed_bytes: u64,
}

/// `wimlib_progress_func_t`; `info` points to a `union wimlib_progress_info`.
pub type wimlib_progress_func_t = unsafe extern "C" fn(
    msg_type: c_int,
    info: *mut wimlib_progress_info_write_streams,
    progctx: *mut std::ffi::c_void,
) -> c_int;

extern "C" {
    pub fn wimlib_register_progress_function(
        wim: *mut WIMStruct,
        progfunc: Option<wimlib_progress_func_t>,
        progctx: *mut std::ffi::c_void,
    );
}

extern "C" {
    pub fn wimlib_reference_resource_files(
        wim: *mut WIMStruct,
        resource_wimfiles_or_globs: *const *const wimlib_tchar,
        count: c_uint,
        ref_flags: c_int,
        open_flags: c_int,
    ) -> c_int;
}
