//! Launching the helper through UAC and connecting to its pipe.

use std::io;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::PathBuf;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    LocalFree, ERROR_CANCELLED, ERROR_FILE_NOT_FOUND, ERROR_PIPE_BUSY, WAIT_OBJECT_0,
};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::{GetTokenInformation, TokenUser, TOKEN_QUERY, TOKEN_USER};
use windows_sys::Win32::System::Threading::{
    GetCurrentProcess, OpenProcessToken, WaitForSingleObject,
};
use windows_sys::Win32::UI::Shell::{
    ShellExecuteExW, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_HIDE;

use super::pipe::ClientPipe;
use crate::flash::{random_token, AccessError, HelperConnection, HelperLauncher};
use crate::winio::wide;

/// File name of the helper, next to the executable (and the FFI library).
const HELPER_EXE: &str = "fluoro_helper.exe";
/// How long the user has to answer the UAC prompt and the helper to open its pipe.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(120);
const RETRY: Duration = Duration::from_millis(50);

/// Starts `fluoro_helper.exe` with the `runas` verb: one UAC prompt per Flash.
#[derive(Default)]
pub struct ElevatedHelperLauncher;

impl ElevatedHelperLauncher {
    pub fn new() -> Self {
        Self
    }
}

fn helper_path() -> Result<PathBuf, AccessError> {
    let exe = std::env::current_exe().map_err(|e| AccessError::Unavailable(e.to_string()))?;
    let path = exe
        .parent()
        .map(|dir| dir.join(HELPER_EXE))
        .filter(|path| path.is_file())
        .ok_or_else(|| AccessError::Unavailable(format!("{HELPER_EXE} is missing")))?;

    Ok(path)
}

/// The SID of the user running this process, as `S-1-5-21-...`.
fn current_user_sid() -> io::Result<String> {
    let mut token = std::ptr::null_mut();
    // SAFETY: the pseudo handle of the current process is always valid; `token` is an output.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `token` is a fresh handle we own.
    let token = unsafe { OwnedHandle::from_raw_handle(token) };
    let mut needed = 0u32;
    // SAFETY: the first call only asks how large the buffer must be.
    unsafe {
        GetTokenInformation(
            std::os::windows::io::AsRawHandle::as_raw_handle(&token),
            TokenUser,
            std::ptr::null_mut(),
            0,
            &mut needed,
        )
    };
    // 8-byte aligned storage for the TOKEN_USER the call writes.
    let mut buffer = vec![0u64; (needed as usize).div_ceil(8).max(1)];
    // SAFETY: the buffer is at least `needed` bytes.
    let ok = unsafe {
        GetTokenInformation(
            std::os::windows::io::AsRawHandle::as_raw_handle(&token),
            TokenUser,
            buffer.as_mut_ptr().cast(),
            needed,
            &mut needed,
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: the call filled the buffer with a TOKEN_USER (aligned, see above).
    let sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    let mut text = std::ptr::null_mut();
    // SAFETY: `sid` points into `buffer`; `text` receives a LocalAlloc'd UTF-16 string.
    if unsafe { ConvertSidToStringSidW(sid, &mut text) } == 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `text` is NUL terminated; it is read, then freed exactly once.
    let sid = unsafe {
        let mut length = 0;
        while *text.add(length) != 0 {
            length += 1;
        }
        let sid = String::from_utf16_lossy(std::slice::from_raw_parts(text, length));
        LocalFree(text.cast());
        sid
    };

    Ok(sid)
}

/// Runs `file` elevated and returns a handle to the new process, if Windows gave one.
fn run_as_administrator(
    file: &std::path::Path,
    parameters: &str,
) -> Result<Option<OwnedHandle>, AccessError> {
    let verb = wide("runas");
    let file = wide(&file.to_string_lossy());
    let parameters = wide(parameters);
    // SAFETY: an all-zero SHELLEXECUTEINFOW is valid; the fields set below are the ones used.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = parameters.as_ptr();
    info.nShow = SW_HIDE;
    // SAFETY: `info` and the strings it points to live until the call returns.
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        let error = io::Error::last_os_error();
        // The user pressing "No" on the UAC prompt.
        return Err(if error.raw_os_error() == Some(ERROR_CANCELLED as i32) {
            AccessError::Denied
        } else {
            AccessError::Unavailable(format!("cannot start the helper: {error}"))
        });
    }

    Ok((!info.hProcess.is_null())
        // SAFETY: with SEE_MASK_NOCLOSEPROCESS the handle is ours to close.
        .then(|| unsafe { OwnedHandle::from_raw_handle(info.hProcess) }))
}

fn exited(process: &Option<OwnedHandle>) -> bool {
    process.as_ref().is_some_and(|process| {
        // SAFETY: a live process handle; a zero timeout only polls.
        unsafe {
            WaitForSingleObject(std::os::windows::io::AsRawHandle::as_raw_handle(process), 0)
                == WAIT_OBJECT_0
        }
    })
}

impl HelperLauncher for ElevatedHelperLauncher {
    fn launch(&self, token: &str) -> Result<Box<dyn HelperConnection>, AccessError> {
        let helper = helper_path()?;
        let unavailable = |e: io::Error| AccessError::Unavailable(e.to_string());
        let suffix = random_token().map_err(unavailable)?;
        let pipe = format!(r"\\.\pipe\fluoro-helper-{}", &suffix[..32]);
        let sid = current_user_sid().map_err(unavailable)?;
        let process = run_as_administrator(
            &helper,
            &format!("--pipe {pipe} --token {token} --sid {sid}"),
        )?;

        let started = Instant::now();
        loop {
            match ClientPipe::open(&pipe) {
                Ok(connection) => return Ok(Box::new(connection)),
                Err(e) => {
                    let retry = matches!(
                        e.raw_os_error().map(|c| c as u32),
                        Some(ERROR_FILE_NOT_FOUND | ERROR_PIPE_BUSY)
                    );
                    if !retry {
                        return Err(unavailable(e));
                    }
                }
            }
            if exited(&process) {
                return Err(AccessError::Unavailable(
                    "the helper exited before it was ready".into(),
                ));
            }
            if started.elapsed() >= CONNECT_TIMEOUT {
                return Err(AccessError::Unavailable("the helper did not answer".into()));
            }
            std::thread::sleep(RETRY);
        }
    }
}
