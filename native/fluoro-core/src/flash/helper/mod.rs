//! The one-shot helper protocol (ADR 0002): on Windows a Flash needs administrator rights,
//! so the app launches `fluoro_helper` elevated at Flash time. The helper accepts a single
//! authenticated connection, runs the very same engine as every other OS, reports its
//! events over the connection and exits.
//!
//! Everything here is platform independent and runs against in-memory connections in tests;
//! only the named pipe, the UAC launch and the Windows Drive access are Windows code.

mod client;
mod memory;
pub(crate) mod protocol;
mod server;
mod token;

use std::io::{self, Read, Write};
use std::time::Duration;

pub use client::{HelperFlashRunner, HelperLauncher};
pub use memory::{
    memory_pipe, InProcessHelperLauncher, MemoryConnection, MemoryConnector, MemoryListener,
};
pub use server::{serve_helper, HelperLimits, HelperOutcome};
pub(crate) use token::fill_random;
pub use token::random_token;

/// One end of a connection between the app and the helper.
pub trait HelperConnection: Read + Write + Send {
    /// Waits up to `timeout` until something can be read: data, or the peer going away
    /// (the read then reports it). Lets one thread watch for a `Cancel` without blocking
    /// its writes, which a named pipe handle would otherwise serialize.
    fn wait_readable(&mut self, timeout: Duration) -> io::Result<bool>;
}

/// Where the helper waits for the app.
pub trait HelperListener {
    /// Waits up to `timeout` for a client; `None` when nobody came.
    fn accept(&mut self, timeout: Duration) -> io::Result<Option<Box<dyn HelperConnection>>>;
}
