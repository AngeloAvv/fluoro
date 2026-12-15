//! Windows Drive access and the helper's pipe and launch. Only compiled on Windows; the
//! protocol and the rules it enforces live in `flash::helper` and run everywhere.
//!
//! Not exercised by the Linux test suite: it is type-checked for `x86_64-pc-windows-gnu`
//! and meant to be verified on a real Windows machine (ticket 14, manual check).

mod access;
mod launcher;
mod pipe;

pub use access::WindowsDriveAccess;
pub use launcher::ElevatedHelperLauncher;
pub use pipe::{serve_named_pipe, HelperArguments};
