//! Editing and converting WIM files with wimlib (`fluoro-wim-sys`).
//!
//! Where [`super::split_wim`] only copies resources between containers, this is for what needs
//! a real WIM implementation: adding a file to an image (Customization), recompressing an
//! ESD's solid resources into a plain WIM (ticket 10). One [`Wim`] is one wimlib `WIMStruct`;
//! every call is synchronous and not cancellable once started.

use std::ffi::OsStr;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Once;

use fluoro_wim_sys as sys;

use crate::scratch::ScratchDir;

/// What went wrong in wimlib, or around it.
#[derive(Debug)]
pub enum WimEditError {
    /// wimlib failed: its error code and message.
    Wimlib {
        code: i32,
        message: String,
    },
    /// A path wimlib cannot be given (it has a NUL, or is not valid text for wimlib).
    BadPath(PathBuf),
    /// The image number does not exist in the WIM.
    NoSuchImage(u32),
    /// The progress callback asked to stop.
    Cancelled,
    Io(io::Error),
}

impl fmt::Display for WimEditError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            WimEditError::Wimlib { code, message } => write!(f, "wimlib error {code}: {message}"),
            WimEditError::BadPath(p) => write!(f, "{} is not a path wimlib can use", p.display()),
            WimEditError::NoSuchImage(n) => write!(f, "the WIM has no image {n}"),
            WimEditError::Cancelled => write!(f, "cancelled"),
            WimEditError::Io(e) => write!(f, "{e}"),
        }
    }
}

impl std::error::Error for WimEditError {}

impl From<io::Error> for WimEditError {
    fn from(e: io::Error) -> Self {
        WimEditError::Io(e)
    }
}

/// The compression of a WIM that is created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WimCompression {
    None,
    Xpress,
    /// What Windows installers use for `install.wim`.
    Lzx,
    Lzms,
}

impl WimCompression {
    fn code(self) -> i32 {
        match self {
            WimCompression::None => sys::WIMLIB_COMPRESSION_TYPE_NONE,
            WimCompression::Xpress => sys::WIMLIB_COMPRESSION_TYPE_XPRESS,
            WimCompression::Lzx => sys::WIMLIB_COMPRESSION_TYPE_LZX,
            WimCompression::Lzms => sys::WIMLIB_COMPRESSION_TYPE_LZMS,
        }
    }
}

/// A WIM string for wimlib: UTF-16 on Windows, UTF-8 elsewhere, NUL-terminated.
fn tstr(text: &OsStr) -> Result<Vec<sys::wimlib_tchar>, WimEditError> {
    #[cfg(windows)]
    let mut units: Vec<sys::wimlib_tchar> = {
        use std::os::windows::ffi::OsStrExt;
        text.encode_wide().collect()
    };
    #[cfg(not(windows))]
    let mut units: Vec<sys::wimlib_tchar> = {
        use std::os::unix::ffi::OsStrExt;
        text.as_bytes()
            .iter()
            .map(|b| *b as sys::wimlib_tchar)
            .collect()
    };
    if units.contains(&0) {
        return Err(WimEditError::BadPath(PathBuf::from(text)));
    }
    units.push(0);

    Ok(units)
}

fn from_tstr(ptr: *const sys::wimlib_tchar) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: wimlib returns static NUL-terminated strings for its error codes.
    unsafe {
        #[cfg(windows)]
        {
            let mut len = 0;
            while *ptr.add(len) != 0 {
                len += 1;
            }
            String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len))
        }
        #[cfg(not(windows))]
        {
            std::ffi::CStr::from_ptr(ptr).to_string_lossy().into_owned()
        }
    }
}

fn init() {
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        // SAFETY: global init is called once, before any other wimlib call.
        unsafe {
            sys::wimlib_set_print_errors(false);
            // wimlib would otherwise convert paths with the locale; Fluoro always passes UTF-8
            // and never needs wimlib's backup/restore privileges.
            #[cfg(windows)]
            let flags = 0x2; // WIMLIB_INIT_FLAG_DONT_ACQUIRE_PRIVILEGES
            #[cfg(not(windows))]
            let flags = 0x1; // WIMLIB_INIT_FLAG_ASSUME_UTF8
            sys::wimlib_global_init(flags);
        }
    });
}

fn check(code: i32) -> Result<(), WimEditError> {
    if code == sys::WIMLIB_ERR_SUCCESS {
        return Ok(());
    }
    // SAFETY: any code is accepted by the lookup.
    let message = from_tstr(unsafe { sys::wimlib_get_error_string(code) });

    Err(WimEditError::Wimlib { code, message })
}

/// An opened or new WIM (or ESD).
pub struct Wim {
    raw: *mut sys::WIMStruct,
}

// SAFETY: a `WIMStruct` has no thread affinity; it is only ever used from one thread at a time
// because every method takes `&self`/`&mut self` and the type is not `Sync`.
unsafe impl Send for Wim {}

impl Drop for Wim {
    fn drop(&mut self) {
        // SAFETY: `raw` came from wimlib and is freed exactly once.
        unsafe { sys::wimlib_free(self.raw) };
    }
}

impl Wim {
    /// Opens an existing WIM or ESD; `writable` is required to [`overwrite`](Self::overwrite)
    /// it.
    pub fn open(path: &Path, writable: bool) -> Result<Self, WimEditError> {
        init();
        let path = tstr(path.as_os_str())?;
        let mut raw = std::ptr::null_mut();
        let flags = if writable {
            sys::WIMLIB_OPEN_FLAG_WRITE_ACCESS
        } else {
            0
        };
        // SAFETY: `path` is NUL-terminated and `raw` is a valid out pointer.
        check(unsafe { sys::wimlib_open_wim(path.as_ptr(), flags, &mut raw) })?;

        Ok(Self { raw })
    }

    /// A new, empty WIM kept in memory until [`write`](Self::write).
    pub fn create(compression: WimCompression) -> Result<Self, WimEditError> {
        init();
        let mut raw = std::ptr::null_mut();
        // SAFETY: `raw` is a valid out pointer.
        check(unsafe { sys::wimlib_create_new_wim(compression.code(), &mut raw) })?;

        Ok(Self { raw })
    }

    pub fn image_count(&self) -> Result<u32, WimEditError> {
        let mut info = sys::wimlib_wim_info::default();
        // SAFETY: `info` is a properly laid out out-struct.
        check(unsafe { sys::wimlib_get_wim_info(self.raw, &mut info) })?;

        Ok(info.image_count)
    }

    /// Adds an empty image and returns its (1-based) number.
    pub fn add_empty_image(&mut self, name: &str) -> Result<u32, WimEditError> {
        let name = tstr(OsStr::new(name))?;
        let mut index = 0;
        // SAFETY: valid strings and out pointer.
        check(unsafe { sys::wimlib_add_empty_image(self.raw, name.as_ptr(), &mut index) })?;

        Ok(index as u32)
    }

    /// Adds the file or directory tree at `source` to `image` at `wim_path` (like
    /// `\Windows\System32\file.xml`), replacing what is already there.
    pub fn add_path(
        &mut self,
        image: u32,
        source: &Path,
        wim_path: &str,
    ) -> Result<(), WimEditError> {
        self.require_image(image)?;
        let source = tstr(source.as_os_str())?;
        let target = tstr(OsStr::new(wim_path))?;
        // SAFETY: valid strings; no flags (existing files are replaced).
        check(unsafe {
            sys::wimlib_add_tree(self.raw, image as i32, source.as_ptr(), target.as_ptr(), 0)
        })
    }

    /// Makes the other parts of a split WIM (`.swm`) available to this one, the part holding
    /// the image metadata, so that its files can be read.
    pub fn reference_parts(&mut self, parts: &[&Path]) -> Result<(), WimEditError> {
        let strings = parts
            .iter()
            .map(|p| tstr(p.as_os_str()))
            .collect::<Result<Vec<_>, _>>()?;
        let pointers: Vec<*const sys::wimlib_tchar> = strings.iter().map(|s| s.as_ptr()).collect();
        // SAFETY: `pointers` hold `count` NUL-terminated strings, alive for the call.
        check(unsafe {
            sys::wimlib_reference_resource_files(
                self.raw,
                pointers.as_ptr(),
                pointers.len() as u32,
                0,
                0,
            )
        })
    }

    /// The content of the file at `wim_path` in `image`.
    pub fn read_file(&self, image: u32, wim_path: &str) -> Result<Vec<u8>, WimEditError> {
        self.require_image(image)?;
        let scratch = ScratchDir::new("wim-read")?;
        let target = tstr(scratch.path().as_os_str())?;
        let path = tstr(OsStr::new(wim_path))?;
        let paths = [path.as_ptr()];
        // SAFETY: valid strings, one path.
        check(unsafe {
            sys::wimlib_extract_paths(
                self.raw,
                image as i32,
                target.as_ptr(),
                paths.as_ptr(),
                1,
                sys::WIMLIB_EXTRACT_FLAG_NO_PRESERVE_DIR_STRUCTURE,
            )
        })?;
        let name = wim_path.rsplit(['\\', '/']).next().unwrap_or(wim_path);

        Ok(fs::read(scratch.path().join(name))?)
    }

    /// Saves the changes into the file this WIM was opened from (appending in place when it
    /// can). The WIM must have been opened `writable`.
    pub fn overwrite(&mut self) -> Result<(), WimEditError> {
        // SAFETY: plain call; 0 threads = as many as there are processors.
        check(unsafe { sys::wimlib_overwrite(self.raw, 0, 0) })
    }

    /// Writes the WIM (all its images) to a new file.
    pub fn write(&mut self, path: &Path) -> Result<(), WimEditError> {
        self.write_with(path, 0)
    }

    /// Writes the WIM with one solid-compressed block set, as an ESD is. Tests use it to
    /// build ESD fixtures.
    pub fn write_solid(&mut self, path: &Path) -> Result<(), WimEditError> {
        self.write_with(path, sys::WIMLIB_WRITE_FLAG_SOLID)
    }

    fn write_with(&mut self, path: &Path, flags: i32) -> Result<(), WimEditError> {
        let path = tstr(path.as_os_str())?;
        // SAFETY: valid string; all images, as many threads as processors.
        check(unsafe {
            sys::wimlib_write(self.raw, path.as_ptr(), sys::WIMLIB_ALL_IMAGES, flags, 0)
        })
    }

    /// [`write`](Self::write), calling `progress(done, total)` as data is written; it returns
    /// `false` to abort the write.
    pub fn write_reporting(
        &mut self,
        path: &Path,
        progress: &mut dyn FnMut(u64, u64) -> bool,
    ) -> Result<(), WimEditError> {
        /// What the C callback gets back as its context.
        struct Context<'a> {
            progress: &'a mut dyn FnMut(u64, u64) -> bool,
        }

        unsafe extern "C" fn on_progress(
            msg: i32,
            info: *mut sys::wimlib_progress_info_write_streams,
            context: *mut std::ffi::c_void,
        ) -> i32 {
            if msg != sys::WIMLIB_PROGRESS_MSG_WRITE_STREAMS || info.is_null() {
                return sys::WIMLIB_PROGRESS_STATUS_CONTINUE;
            }
            // SAFETY: wimlib passes the `write_streams` member for this message, and the
            // context is the `Context` this call registered, alive for the whole write.
            let (info, context) = unsafe { (*info, &mut *(context as *mut Context)) };
            // A panic must not unwind into C: stop the write instead.
            let keep_going = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                (context.progress)(info.completed_bytes, info.total_bytes)
            }))
            .unwrap_or(false);
            if keep_going {
                sys::WIMLIB_PROGRESS_STATUS_CONTINUE
            } else {
                sys::WIMLIB_PROGRESS_STATUS_ABORT
            }
        }

        let mut context = Context { progress };
        // SAFETY: the context outlives the registration, which is removed before returning.
        unsafe {
            sys::wimlib_register_progress_function(
                self.raw,
                Some(on_progress),
                &mut context as *mut Context as *mut std::ffi::c_void,
            );
        }
        let result = self.write_with(path, 0);
        // SAFETY: unregisters the callback before `context` goes away.
        unsafe { sys::wimlib_register_progress_function(self.raw, None, std::ptr::null_mut()) };

        match result {
            Err(WimEditError::Wimlib { code, .. })
                if code == sys::WIMLIB_ERR_ABORTED_BY_PROGRESS =>
            {
                Err(WimEditError::Cancelled)
            }
            other => other,
        }
    }

    /// Copies every image of `self` (or only `image`) into `dest`.
    pub fn export_into(&mut self, image: Option<u32>, dest: &mut Wim) -> Result<(), WimEditError> {
        let number = match image {
            Some(n) => {
                self.require_image(n)?;
                n as i32
            }
            None => sys::WIMLIB_ALL_IMAGES,
        };
        // SAFETY: both structs are alive; null name/description keep the source's.
        check(unsafe {
            sys::wimlib_export_image(
                self.raw,
                number,
                dest.raw,
                std::ptr::null(),
                std::ptr::null(),
                0,
            )
        })
    }

    fn require_image(&self, image: u32) -> Result<(), WimEditError> {
        if image == 0 || image > self.image_count()? {
            return Err(WimEditError::NoSuchImage(image));
        }

        Ok(())
    }
}

/// Which images of a WIM to edit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Images {
    All,
    One(u32),
    /// The Windows Setup image of a boot WIM: the second image, or the only one of a WIM that
    /// has just one.
    Setup,
}

/// Adds `contents` as the file `wim_path` to the images of the WIM at `wim`, in place.
pub fn add_file(
    wim: &Path,
    images: Images,
    wim_path: &str,
    contents: &[u8],
) -> Result<(), WimEditError> {
    let scratch = ScratchDir::new("wim-add")?;
    let source = scratch.path().join("content");
    fs::write(&source, contents)?;
    let mut opened = Wim::open(wim, true)?;
    let numbers: Vec<u32> = match images {
        Images::All => (1..=opened.image_count()?).collect(),
        Images::One(n) => vec![n],
        Images::Setup => vec![opened.image_count()?.min(2)],
    };
    for image in numbers {
        opened.add_path(image, &source, wim_path)?;
    }

    opened.overwrite()
}

/// Converts an ESD (solid, LZMS-compressed) to a regular WIM with LZX compression, which the
/// FAT32 splitter and every Windows Setup can use. All images are kept.
pub fn export_esd_to_wim(esd: &Path, wim: &Path) -> Result<(), WimEditError> {
    export_esd_to_wim_with_progress(esd, wim, &mut |_, _| true)
}

/// [`export_esd_to_wim`] reporting `(bytes done, bytes total)` of the file data written, in
/// uncompressed bytes, while it runs. `progress` returns `false` to stop: the conversion then
/// ends with [`WimEditError::Cancelled`] and `wim` is removed.
pub fn export_esd_to_wim_with_progress(
    esd: &Path,
    wim: &Path,
    progress: &mut dyn FnMut(u64, u64) -> bool,
) -> Result<(), WimEditError> {
    let mut source = Wim::open(esd, false)?;
    let mut dest = Wim::create(WimCompression::Lzx)?;
    source.export_into(None, &mut dest)?;
    let result = dest.write_reporting(wim, progress);
    if result.is_err() {
        let _ = fs::remove_file(wim);
    }

    result
}
