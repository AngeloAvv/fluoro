//! The app's side: launch the elevated helper, hand it the Flash, relay its events.

use std::time::Duration;

use super::protocol::{recv_event, send_client, ClientMessage};
use super::{random_token, HelperConnection};
use crate::flash::{
    AccessError, CancelToken, FlashError, FlashErrorKind, FlashEvent, FlashPhase, FlashRequest,
    FlashRunner,
};

/// Starts the helper with elevated rights and connects to it.
pub trait HelperLauncher: Send + Sync {
    /// Launches the helper, giving it `token` (and a pipe only the helper and this process
    /// can open), and returns a connection to it. This is where the OS asks the user to
    /// authorize: a refusal is [`AccessError::Denied`].
    fn launch(&self, token: &str) -> Result<Box<dyn HelperConnection>, AccessError>;
}

/// A [`FlashRunner`] that has the Flash performed by a one-shot helper.
pub struct HelperFlashRunner {
    launcher: Box<dyn HelperLauncher>,
}

/// How often a waiting runner looks at its [`CancelToken`].
const POLL: Duration = Duration::from_millis(50);

impl HelperFlashRunner {
    pub fn new(launcher: Box<dyn HelperLauncher>) -> Self {
        Self { launcher }
    }
}

fn failed(kind: FlashErrorKind, detail: impl Into<String>) -> FlashEvent {
    FlashEvent::Failed(FlashError::new(kind, detail))
}

fn launch_error(error: AccessError) -> FlashEvent {
    match error {
        AccessError::Denied => failed(FlashErrorKind::AccessDenied, error.to_string()),
        AccessError::Unsupported => failed(FlashErrorKind::Unsupported, error.to_string()),
        other => failed(FlashErrorKind::AccessUnavailable, other.to_string()),
    }
}

impl FlashRunner for HelperFlashRunner {
    fn run(&self, request: &FlashRequest, cancel: &CancelToken, emit: &mut dyn FnMut(FlashEvent)) {
        emit(FlashEvent::PhaseStarted(FlashPhase::Preparing));
        let token = match random_token() {
            Ok(token) => token,
            Err(e) => return emit(failed(FlashErrorKind::Internal, e.to_string())),
        };
        let mut connection = match self.launcher.launch(&token) {
            Ok(connection) => connection,
            Err(e) => return emit(launch_error(e)),
        };
        if cancel.is_cancelled() {
            // Nothing was asked of the helper yet: dropping the connection makes it leave.
            return emit(FlashEvent::Cancelled);
        }
        let hello = ClientMessage::Hello { token };
        if let Err(e) = send_client(&mut connection, &hello)
            .and_then(|()| send_client(&mut connection, &ClientMessage::Start(request.clone())))
        {
            return emit(failed(FlashErrorKind::AccessUnavailable, e.to_string()));
        }

        relay(connection.as_mut(), cancel, emit);
    }
}

/// Forwards the helper's events until one of them ends the Flash; ends it with a failure
/// when the helper vanishes first.
fn relay(
    connection: &mut dyn HelperConnection,
    cancel: &CancelToken,
    emit: &mut dyn FnMut(FlashEvent),
) {
    let mut cancel_sent = false;
    let mut last_phase = Some(FlashPhase::Preparing);
    loop {
        if cancel.is_cancelled() && !cancel_sent {
            cancel_sent = true;
            // A failed send means the helper is gone: the read below reports it.
            let _ = send_client(connection, &ClientMessage::Cancel);
        }
        match connection.wait_readable(POLL) {
            Ok(false) => continue,
            Ok(true) => {}
            Err(e) => return emit(failed(FlashErrorKind::AccessUnavailable, e.to_string())),
        }
        let event = match recv_event(connection) {
            Ok(event) => event,
            Err(e) => {
                return emit(failed(
                    FlashErrorKind::AccessUnavailable,
                    format!("the helper stopped unexpectedly: {e}"),
                ))
            }
        };
        let ends = matches!(
            event,
            FlashEvent::Succeeded | FlashEvent::Cancelled | FlashEvent::Failed(_)
        );
        // The app already announced `Preparing` while the user authorized the helper.
        let repeated = matches!(&event, FlashEvent::PhaseStarted(p) if Some(*p) == last_phase);
        if let FlashEvent::PhaseStarted(phase) = &event {
            last_phase = Some(*phase);
        }
        if !repeated {
            emit(event);
        }
        if ends {
            return;
        }
    }
}
