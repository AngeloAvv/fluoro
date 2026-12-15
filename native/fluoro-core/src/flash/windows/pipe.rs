//! The helper's named pipe: one instance, readable and writable only by the app's user (and
//! administrators), refusing remote clients, serving one connection at a time.

use std::fs::{File, OpenOptions};
use std::io::{self, Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use std::sync::Arc;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{
    LocalFree, ERROR_BROKEN_PIPE, ERROR_PIPE_CONNECTED, ERROR_PIPE_LISTENING, HANDLE,
    INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows_sys::Win32::Security::{PSECURITY_DESCRIPTOR, SECURITY_ATTRIBUTES};
use windows_sys::Win32::Storage::FileSystem::{
    FlushFileBuffers, ReadFile, WriteFile, FILE_FLAG_FIRST_PIPE_INSTANCE, PIPE_ACCESS_DUPLEX,
};
use windows_sys::Win32::System::Pipes::{
    ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, PeekNamedPipe,
    SetNamedPipeHandleState, PIPE_NOWAIT, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
    PIPE_TYPE_BYTE, PIPE_WAIT,
};

use super::access::WindowsDriveAccess;
use crate::drive::WindowsDriveEnumerator;
use crate::flash::{serve_helper, HelperConnection, HelperLimits, HelperListener, HelperOutcome};
use crate::winio::wide;

const BUFFER: u32 = 64 * 1024;
const POLL: Duration = Duration::from_millis(10);

/// What the app passes to the helper on its command line.
pub struct HelperArguments {
    /// `\\.\pipe\...`, unguessable.
    pub pipe: String,
    /// The secret the app must present first.
    pub token: String,
    /// SID of the user running the app: the only user, besides administrators, allowed to
    /// open the pipe.
    pub client_sid: String,
}

impl HelperArguments {
    /// Parses `--pipe <name> --token <secret> --sid <sid>`.
    pub fn parse(args: impl IntoIterator<Item = String>) -> Option<Self> {
        let (mut pipe, mut token, mut client_sid) = (None, None, None);
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let value = args.next()?;
            match flag.as_str() {
                "--pipe" => pipe = Some(value),
                "--token" => token = Some(value),
                "--sid" => client_sid = Some(value),
                _ => return None,
            }
        }

        Some(Self {
            pipe: pipe.filter(|p| p.starts_with(r"\\.\pipe\"))?,
            token: token.filter(|t| !t.is_empty())?,
            client_sid: client_sid?,
        })
    }
}

/// Runs the helper: creates the pipe, serves one Flash on the Windows Drives, returns.
pub fn serve_named_pipe(arguments: &HelperArguments) -> io::Result<HelperOutcome> {
    let mut listener = PipeListener::create(&arguments.pipe, &arguments.client_sid)?;

    Ok(serve_helper(
        &mut listener,
        &arguments.token,
        &WindowsDriveEnumerator::new(),
        &WindowsDriveAccess::new(),
        &HelperLimits::default(),
    ))
}

fn raw(handle: &OwnedHandle) -> HANDLE {
    handle.as_raw_handle()
}

/// Whether bytes (or the end of the pipe) are there to read within `timeout`.
fn readable(handle: HANDLE, timeout: Duration) -> bool {
    let started = Instant::now();
    loop {
        let mut available = 0u32;
        // SAFETY: the handle is a live pipe; only the available-bytes output is requested.
        let ok = unsafe {
            PeekNamedPipe(
                handle,
                std::ptr::null_mut(),
                0,
                std::ptr::null_mut(),
                &mut available,
                std::ptr::null_mut(),
            )
        };
        // A broken pipe is "readable": the read reports the end.
        if ok == 0 || available > 0 {
            return true;
        }
        let waited = started.elapsed();
        if waited >= timeout {
            return false;
        }
        std::thread::sleep(POLL.min(timeout - waited));
    }
}

struct PipeListener {
    pipe: Arc<OwnedHandle>,
}

impl PipeListener {
    fn create(name: &str, client_sid: &str) -> io::Result<Self> {
        // Owner-less DACL: the app's user may read and write, SYSTEM and administrators have
        // full control, nobody else gets in.
        let sddl = wide(&format!(
            "D:P(A;;GRGW;;;{client_sid})(A;;GA;;;SY)(A;;GA;;;BA)"
        ));
        let mut descriptor: PSECURITY_DESCRIPTOR = std::ptr::null_mut();
        // SAFETY: `sddl` is NUL terminated; `descriptor` receives a LocalAlloc'd block.
        let converted = unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                sddl.as_ptr(),
                SDDL_REVISION_1,
                &mut descriptor,
                std::ptr::null_mut(),
            )
        };
        if converted == 0 {
            return Err(io::Error::last_os_error());
        }
        let attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        let name = wide(name);
        // SAFETY: `name` and `attributes` outlive the call. One instance only, and it must be
        // the first: a squatter that created the pipe earlier makes this fail.
        let handle = unsafe {
            CreateNamedPipeW(
                name.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE,
                PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_NOWAIT | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                BUFFER,
                BUFFER,
                0,
                &attributes,
            )
        };
        let error = io::Error::last_os_error();
        // SAFETY: the descriptor was allocated by the conversion above and is freed once.
        unsafe { LocalFree(descriptor) };
        if handle == INVALID_HANDLE_VALUE {
            return Err(error);
        }

        // SAFETY: a fresh handle nobody else owns.
        Ok(Self {
            pipe: Arc::new(unsafe { OwnedHandle::from_raw_handle(handle) }),
        })
    }

    fn set_mode(&self, mode: u32) {
        // SAFETY: a live pipe handle and a valid mode pointer.
        unsafe {
            SetNamedPipeHandleState(raw(&self.pipe), &mode, std::ptr::null(), std::ptr::null())
        };
    }
}

impl HelperListener for PipeListener {
    fn accept(&mut self, timeout: Duration) -> io::Result<Option<Box<dyn HelperConnection>>> {
        // Waiting for a client without blocking (so the helper can give up on time): the
        // pipe is in non-blocking mode until somebody connects.
        self.set_mode(PIPE_NOWAIT);
        let started = Instant::now();
        loop {
            // SAFETY: a live pipe handle; no OVERLAPPED is used.
            let connected = unsafe { ConnectNamedPipe(raw(&self.pipe), std::ptr::null_mut()) };
            if connected != 0 {
                break;
            }
            match io::Error::last_os_error().raw_os_error().map(|c| c as u32) {
                Some(ERROR_PIPE_CONNECTED) => break,
                Some(ERROR_PIPE_LISTENING) => {
                    if started.elapsed() >= timeout {
                        return Ok(None);
                    }
                    std::thread::sleep(POLL);
                }
                _ => return Err(io::Error::last_os_error()),
            }
        }
        self.set_mode(PIPE_WAIT);

        Ok(Some(Box::new(PipeConnection {
            pipe: self.pipe.clone(),
        })))
    }
}

/// The server end of the pipe while a client is connected. Ending it disconnects the client
/// after everything written has been read, and frees the pipe for the next client.
struct PipeConnection {
    pipe: Arc<OwnedHandle>,
}

impl Drop for PipeConnection {
    fn drop(&mut self) {
        // SAFETY: a live pipe handle. Flushing waits for the client to read what is pending,
        // without which the disconnect would discard the last events.
        unsafe {
            FlushFileBuffers(raw(&self.pipe));
            DisconnectNamedPipe(raw(&self.pipe));
        }
    }
}

impl Read for PipeConnection {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let mut read = 0u32;
        // SAFETY: the buffer is valid for its length; no OVERLAPPED is used.
        let ok = unsafe {
            ReadFile(
                raw(&self.pipe),
                buffer.as_mut_ptr().cast(),
                buffer.len() as u32,
                &mut read,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            let error = io::Error::last_os_error();
            if error.raw_os_error() == Some(ERROR_BROKEN_PIPE as i32) {
                return Ok(0);
            }

            return Err(error);
        }

        Ok(read as usize)
    }
}

impl Write for PipeConnection {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let mut written = 0u32;
        // SAFETY: the data is valid for its length; no OVERLAPPED is used.
        let ok = unsafe {
            WriteFile(
                raw(&self.pipe),
                data.as_ptr().cast(),
                data.len() as u32,
                &mut written,
                std::ptr::null_mut(),
            )
        };
        if ok == 0 {
            return Err(io::Error::last_os_error());
        }

        Ok(written as usize)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl HelperConnection for PipeConnection {
    fn wait_readable(&mut self, timeout: Duration) -> io::Result<bool> {
        Ok(readable(raw(&self.pipe), timeout))
    }
}

/// The app's end of the pipe.
pub(super) struct ClientPipe {
    file: File,
}

impl ClientPipe {
    pub(super) fn open(name: &str) -> io::Result<Self> {
        Ok(Self {
            file: OpenOptions::new().read(true).write(true).open(name)?,
        })
    }
}

impl Read for ClientPipe {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.file.read(buffer)
    }
}

impl Write for ClientPipe {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        self.file.write(data)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}

impl HelperConnection for ClientPipe {
    fn wait_readable(&mut self, timeout: Duration) -> io::Result<bool> {
        Ok(readable(self.file.as_raw_handle(), timeout))
    }
}
