//! The helper's side: accept one authenticated client, run its Flash, report, return.

use std::time::{Duration, Instant};

use super::protocol::{recv_client, send_event, ClientMessage};
use super::token::tokens_match;
use super::{HelperConnection, HelperListener};
use crate::drive::DriveEnumerator;
use crate::flash::{run_flash, CancelToken, DriveAccess, FlashEvent};

/// How long the helper waits. The helper is elevated, so it never lingers.
#[derive(Debug, Clone, Copy)]
pub struct HelperLimits {
    /// Total time to wait for the app to connect with the right token.
    pub connect_timeout: Duration,
    /// Time a connected peer gets to send each of its first frames.
    pub handshake_timeout: Duration,
}

impl Default for HelperLimits {
    fn default() -> Self {
        Self {
            connect_timeout: Duration::from_secs(60),
            handshake_timeout: Duration::from_secs(10),
        }
    }
}

/// How a helper run ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HelperOutcome {
    /// One Flash ran and its ending event was sent.
    Flashed,
    /// The authenticated app went away before asking for a Flash.
    Abandoned,
    /// Nobody authenticated in time.
    TimedOut,
}

/// Serves exactly one Flash.
///
/// Connections whose first frame is not a `Hello` with `token` are dropped without a reply and
/// the helper keeps waiting. The first authenticated connection owns the helper: once its
/// Flash ended the function returns, so no other connection is ever served; the listener
/// must accept a single instance at a time, so a second client cannot even connect while the
/// Flash runs.
///
/// The Drive is looked up again through `enumerator`, so the system disk is refused here
/// whatever the app sent.
pub fn serve_helper(
    listener: &mut dyn HelperListener,
    token: &str,
    enumerator: &dyn DriveEnumerator,
    access: &dyn DriveAccess,
    limits: &HelperLimits,
) -> HelperOutcome {
    let deadline = Instant::now() + limits.connect_timeout;
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return HelperOutcome::TimedOut;
        }
        let Ok(accepted) = listener.accept(remaining) else {
            return HelperOutcome::TimedOut;
        };
        let Some(mut connection) = accepted else {
            return HelperOutcome::TimedOut;
        };
        if !authenticated(connection.as_mut(), token, limits.handshake_timeout) {
            continue;
        }

        return run_one(connection.as_mut(), enumerator, access, limits);
    }
}

fn authenticated(connection: &mut dyn HelperConnection, token: &str, timeout: Duration) -> bool {
    matches!(
        next_message(connection, timeout),
        Some(ClientMessage::Hello { token: sent }) if tokens_match(&sent, token)
    )
}

fn next_message(connection: &mut dyn HelperConnection, timeout: Duration) -> Option<ClientMessage> {
    if !connection.wait_readable(timeout).ok()? {
        return None;
    }

    recv_client(connection).ok()
}

fn run_one(
    connection: &mut dyn HelperConnection,
    enumerator: &dyn DriveEnumerator,
    access: &dyn DriveAccess,
    limits: &HelperLimits,
) -> HelperOutcome {
    let request = match next_message(connection, limits.handshake_timeout) {
        Some(ClientMessage::Start(request)) => request,
        _ => return HelperOutcome::Abandoned,
    };
    let cancel = CancelToken::new();
    let mut emit = |event: FlashEvent| {
        if send_event(connection, &event).is_err() {
            // The app is gone: nobody watches this Flash any more.
            cancel.cancel();
            return;
        }
        // Between two events, see whether the app asked to stop.
        while connection.wait_readable(Duration::ZERO).unwrap_or(true) {
            match recv_client(connection) {
                Ok(ClientMessage::Cancel) => cancel.cancel(),
                // Anything else, or a closed connection: ignore what is harmless, stop on EOF.
                Ok(_) => {}
                Err(_) => {
                    cancel.cancel();
                    break;
                }
            }
        }
    };
    run_flash(&request, enumerator, access, &cancel, &mut emit);

    HelperOutcome::Flashed
}
