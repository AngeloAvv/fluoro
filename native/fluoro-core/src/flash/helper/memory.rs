//! In-memory stand-ins for the named pipe and the UAC launch, so the helper protocol and the
//! helper's rules run in tests on every OS.

use std::collections::VecDeque;
use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Condvar, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

use super::HelperOutcome;
use super::{serve_helper, HelperConnection, HelperLauncher, HelperLimits, HelperListener};
use crate::drive::DriveEnumerator;
use crate::flash::{AccessError, DriveAccess};

#[derive(Default)]
struct Lane {
    state: Mutex<LaneState>,
    changed: Condvar,
}

#[derive(Default)]
struct LaneState {
    bytes: VecDeque<u8>,
    closed: bool,
}

impl Lane {
    fn close(&self) {
        self.state.lock().unwrap().closed = true;
        self.changed.notify_all();
    }
}

/// One end of an in-memory duplex connection. Dropping it ends the connection for the peer.
pub struct MemoryConnection {
    incoming: Arc<Lane>,
    outgoing: Arc<Lane>,
}

/// Two connected ends.
pub fn memory_pipe() -> (MemoryConnection, MemoryConnection) {
    let (a, b) = (Arc::new(Lane::default()), Arc::new(Lane::default()));

    (
        MemoryConnection {
            incoming: a.clone(),
            outgoing: b.clone(),
        },
        MemoryConnection {
            incoming: b,
            outgoing: a,
        },
    )
}

impl Drop for MemoryConnection {
    fn drop(&mut self) {
        self.outgoing.close();
        self.incoming.close();
    }
}

impl Read for MemoryConnection {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let mut state = self.incoming.state.lock().unwrap();
        while state.bytes.is_empty() && !state.closed {
            state = self.incoming.changed.wait(state).unwrap();
        }
        let count = buffer.len().min(state.bytes.len());
        for slot in &mut buffer[..count] {
            *slot = state.bytes.pop_front().unwrap();
        }

        Ok(count)
    }
}

impl Write for MemoryConnection {
    fn write(&mut self, data: &[u8]) -> io::Result<usize> {
        let mut state = self.outgoing.state.lock().unwrap();
        if state.closed {
            return Err(io::ErrorKind::BrokenPipe.into());
        }
        state.bytes.extend(data);
        self.outgoing.changed.notify_all();

        Ok(data.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl HelperConnection for MemoryConnection {
    fn wait_readable(&mut self, timeout: Duration) -> io::Result<bool> {
        let state = self.incoming.state.lock().unwrap();
        let (state, _) = self
            .incoming
            .changed
            .wait_timeout_while(state, timeout, |s| s.bytes.is_empty() && !s.closed)
            .unwrap();

        Ok(!state.bytes.is_empty() || state.closed)
    }
}

/// A [`HelperListener`] fed by a [`MemoryConnector`].
pub struct MemoryListener {
    incoming: Receiver<MemoryConnection>,
}

/// Connects to a [`MemoryListener`] the way the app connects to the helper's pipe.
#[derive(Clone)]
pub struct MemoryConnector {
    outgoing: Sender<MemoryConnection>,
}

impl MemoryListener {
    pub fn new() -> (MemoryListener, MemoryConnector) {
        let (outgoing, incoming) = mpsc::channel();

        (MemoryListener { incoming }, MemoryConnector { outgoing })
    }
}

impl MemoryConnector {
    /// Opens a connection; `None` once the listener is gone (the helper left).
    pub fn connect(&self) -> Option<MemoryConnection> {
        let (client, server) = memory_pipe();
        self.outgoing.send(server).ok()?;

        Some(client)
    }
}

impl HelperListener for MemoryListener {
    fn accept(&mut self, timeout: Duration) -> io::Result<Option<Box<dyn HelperConnection>>> {
        match self.incoming.recv_timeout(timeout) {
            Ok(connection) => Ok(Some(Box::new(connection))),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => Ok(None),
        }
    }
}

/// A [`HelperLauncher`] that "elevates" by running [`serve_helper`] on a thread of this
/// process, over an in-memory connection. Seam A for the helper protocol and for the
/// helper-driven Flash.
pub struct InProcessHelperLauncher {
    enumerator: Arc<dyn DriveEnumerator>,
    access: Arc<dyn DriveAccess>,
    limits: HelperLimits,
    helpers: Mutex<Vec<JoinHandle<HelperOutcome>>>,
}

impl InProcessHelperLauncher {
    pub fn new(enumerator: Arc<dyn DriveEnumerator>, access: Arc<dyn DriveAccess>) -> Self {
        Self {
            enumerator,
            access,
            limits: HelperLimits {
                connect_timeout: Duration::from_secs(5),
                handshake_timeout: Duration::from_secs(5),
            },
            helpers: Mutex::default(),
        }
    }

    /// Waits for every helper started so far and returns how each one ended.
    pub fn join_helpers(&self) -> Vec<HelperOutcome> {
        let helpers = std::mem::take(&mut *self.helpers.lock().unwrap());

        helpers
            .into_iter()
            .map(|helper| helper.join().expect("the helper thread panicked"))
            .collect()
    }
}

impl HelperLauncher for InProcessHelperLauncher {
    fn launch(&self, token: &str) -> Result<Box<dyn HelperConnection>, AccessError> {
        let (mut listener, connector) = MemoryListener::new();
        let (token, limits) = (token.to_owned(), self.limits);
        let (enumerator, access) = (self.enumerator.clone(), self.access.clone());
        let helper = std::thread::spawn(move || {
            serve_helper(
                &mut listener,
                &token,
                enumerator.as_ref(),
                access.as_ref(),
                &limits,
            )
        });
        self.helpers.lock().unwrap().push(helper);
        let connection = connector
            .connect()
            .ok_or_else(|| AccessError::Unavailable("the helper did not start".into()))?;

        Ok(Box::new(connection))
    }
}
