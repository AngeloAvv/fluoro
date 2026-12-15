//! Wire format between the app and the one-shot helper: length-prefixed frames, each a tag
//! byte followed by little-endian fields. Hand written so the core stays free of
//! dependencies; every enum is matched exhaustively, so a new variant cannot be forgotten.

use std::io::{self, Read, Write};
use std::path::PathBuf;
use std::time::Duration;

use crate::customization::Customization;
use crate::flash::{
    FlashError, FlashErrorKind, FlashEvent, FlashOptions, FlashPhase, FlashRequest, PartitionScheme,
};
use crate::regional::RegionalSettings;

/// Largest accepted frame. Nothing the protocol carries comes close, and the helper must not
/// allocate whatever length an unauthenticated peer announces.
pub const MAX_FRAME: usize = 64 * 1024;

/// What the app sends to the helper.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClientMessage {
    /// Must be the first frame of a connection.
    Hello { token: String },
    /// What to flash. Only the Drive's id travels: the helper looks the Drive up itself.
    Start(FlashRequest),
    /// Stop the running Flash.
    Cancel,
}

fn invalid(why: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, why.to_owned())
}

pub fn write_frame(out: &mut dyn Write, payload: &[u8]) -> io::Result<()> {
    if payload.len() > MAX_FRAME {
        return Err(invalid("frame too large"));
    }
    let mut frame = Vec::with_capacity(4 + payload.len());
    frame.extend_from_slice(&(payload.len() as u32).to_le_bytes());
    frame.extend_from_slice(payload);
    out.write_all(&frame)?;
    out.flush()
}

pub fn read_frame(input: &mut dyn Read) -> io::Result<Vec<u8>> {
    let mut length = [0u8; 4];
    input.read_exact(&mut length)?;
    let length = u32::from_le_bytes(length) as usize;
    if length > MAX_FRAME {
        return Err(invalid("frame too large"));
    }
    let mut payload = vec![0u8; length];
    input.read_exact(&mut payload)?;

    Ok(payload)
}

#[derive(Default)]
struct Encoder(Vec<u8>);

impl Encoder {
    fn tag(tag: u8) -> Self {
        Self(vec![tag])
    }

    fn u8(mut self, value: u8) -> Self {
        self.0.push(value);
        self
    }

    fn u64(mut self, value: u64) -> Self {
        self.0.extend_from_slice(&value.to_le_bytes());
        self
    }

    fn str(mut self, value: &str) -> Self {
        self.0
            .extend_from_slice(&(value.len() as u32).to_le_bytes());
        self.0.extend_from_slice(value.as_bytes());
        self
    }
}

struct Decoder<'a>(&'a [u8]);

impl<'a> Decoder<'a> {
    fn take(&mut self, count: usize) -> io::Result<&'a [u8]> {
        if self.0.len() < count {
            return Err(invalid("truncated frame"));
        }
        let (head, tail) = self.0.split_at(count);
        self.0 = tail;

        Ok(head)
    }

    fn u8(&mut self) -> io::Result<u8> {
        Ok(self.take(1)?[0])
    }

    fn u64(&mut self) -> io::Result<u64> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().unwrap()))
    }

    fn str(&mut self) -> io::Result<String> {
        let length = u32::from_le_bytes(self.take(4)?.try_into().unwrap()) as usize;
        String::from_utf8(self.take(length)?.to_vec()).map_err(|_| invalid("not UTF-8"))
    }

    fn finish(self) -> io::Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(invalid("trailing bytes"))
        }
    }
}

const HELLO: u8 = 0;
const START: u8 = 1;
const CANCEL: u8 = 2;

/// One of the regional values of a request, empty when there are none.
fn regional(request: &FlashRequest, value: fn(&RegionalSettings) -> &String) -> &str {
    request
        .customization
        .regional_settings
        .as_ref()
        .map_or("", |r| value(r).as_str())
}

pub fn encode_client(message: &ClientMessage) -> io::Result<Vec<u8>> {
    Ok(match message {
        ClientMessage::Hello { token } => Encoder::tag(HELLO).str(token),
        ClientMessage::Start(request) => Encoder::tag(START)
            .str(
                request
                    .image_path
                    .to_str()
                    .ok_or_else(|| invalid("image path is not UTF-8"))?,
            )
            .str(&request.drive_id)
            .u8(u8::from(request.verify))
            .u8(request.customization.bits())
            // The account name: a flag, then the name when there is one.
            .u8(u8::from(request.customization.local_account_name.is_some()))
            .str(
                request
                    .customization
                    .local_account_name
                    .as_deref()
                    .unwrap_or(""),
            )
            // The regional settings: a flag, then language, keyboard and time zone.
            .u8(u8::from(request.customization.regional_settings.is_some()))
            .str(regional(request, |r| &r.language))
            .str(regional(request, |r| &r.input_locale))
            .str(regional(request, |r| &r.time_zone))
            .u8(match request.options.partition_scheme {
                PartitionScheme::Mbr => 0,
                PartitionScheme::Gpt => 1,
            })
            .u8(u8::from(request.options.volume_label.is_some()))
            .str(request.options.volume_label.as_deref().unwrap_or("")),
        ClientMessage::Cancel => Encoder::tag(CANCEL),
    }
    .0)
}

pub fn decode_client(frame: &[u8]) -> io::Result<ClientMessage> {
    let mut decoder = Decoder(frame);
    let message = match decoder.u8()? {
        HELLO => ClientMessage::Hello {
            token: decoder.str()?,
        },
        START => ClientMessage::Start(FlashRequest {
            image_path: PathBuf::from(decoder.str()?),
            drive_id: decoder.str()?,
            verify: match decoder.u8()? {
                0 => false,
                1 => true,
                _ => return Err(invalid("not a flag")),
            },
            customization: {
                let mut customization = Customization::from_bits(decoder.u8()?)
                    .ok_or_else(|| invalid("unknown Customization options"))?;
                let has_account = match decoder.u8()? {
                    0 => false,
                    1 => true,
                    _ => return Err(invalid("not a flag")),
                };
                let name = decoder.str()?;
                customization.local_account_name = has_account.then_some(name);
                let has_regional = match decoder.u8()? {
                    0 => false,
                    1 => true,
                    _ => return Err(invalid("not a flag")),
                };
                let language = decoder.str()?;
                let input_locale = decoder.str()?;
                let time_zone = decoder.str()?;
                customization.regional_settings = has_regional.then_some(RegionalSettings {
                    language,
                    input_locale,
                    time_zone,
                });
                customization
            },
            options: {
                let partition_scheme = match decoder.u8()? {
                    0 => PartitionScheme::Mbr,
                    1 => PartitionScheme::Gpt,
                    _ => return Err(invalid("unknown partition scheme")),
                };
                let has_label = match decoder.u8()? {
                    0 => false,
                    1 => true,
                    _ => return Err(invalid("not a flag")),
                };
                let label = decoder.str()?;
                FlashOptions {
                    partition_scheme,
                    volume_label: has_label.then_some(label),
                }
            },
        }),
        CANCEL => ClientMessage::Cancel,
        _ => return Err(invalid("unknown message")),
    };
    decoder.finish()?;

    Ok(message)
}

pub fn send_client(out: &mut dyn Write, message: &ClientMessage) -> io::Result<()> {
    write_frame(out, &encode_client(message)?)
}

pub fn recv_client(input: &mut dyn Read) -> io::Result<ClientMessage> {
    decode_client(&read_frame(input)?)
}

const PHASE_STARTED: u8 = 0;
const PROGRESS: u8 = 1;
const SUCCEEDED: u8 = 2;
const CANCELLED: u8 = 3;
const FAILED: u8 = 4;

fn phase_code(phase: FlashPhase) -> u8 {
    match phase {
        FlashPhase::Preparing => 0,
        FlashPhase::Writing => 1,
        FlashPhase::Finishing => 2,
        FlashPhase::Verifying => 3,
        FlashPhase::Partitioning => 4,
        FlashPhase::Formatting => 5,
        FlashPhase::Copying => 6,
        FlashPhase::Splitting => 7,
        FlashPhase::Customizing => 8,
        FlashPhase::Converting => 9,
    }
}

fn phase_from(code: u8) -> io::Result<FlashPhase> {
    Ok(match code {
        0 => FlashPhase::Preparing,
        1 => FlashPhase::Writing,
        2 => FlashPhase::Finishing,
        3 => FlashPhase::Verifying,
        4 => FlashPhase::Partitioning,
        5 => FlashPhase::Formatting,
        6 => FlashPhase::Copying,
        7 => FlashPhase::Splitting,
        8 => FlashPhase::Customizing,
        9 => FlashPhase::Converting,
        _ => return Err(invalid("unknown phase")),
    })
}

fn kind_code(kind: FlashErrorKind) -> u8 {
    match kind {
        FlashErrorKind::SystemDrive => 0,
        FlashErrorKind::DriveTooSmall => 1,
        FlashErrorKind::DriveNotFound => 2,
        FlashErrorKind::ImageUnreadable => 3,
        FlashErrorKind::Unsupported => 4,
        FlashErrorKind::AccessDenied => 5,
        FlashErrorKind::AccessUnavailable => 6,
        FlashErrorKind::UnmountFailed => 7,
        FlashErrorKind::WriteFailed => 8,
        FlashErrorKind::EjectFailed => 9,
        FlashErrorKind::Internal => 10,
        FlashErrorKind::VerificationFailed => 11,
        FlashErrorKind::DriveRemoved => 12,
        FlashErrorKind::CustomizationFailed => 13,
        FlashErrorKind::NotEnoughTemporarySpace => 14,
        FlashErrorKind::ConversionFailed => 15,
    }
}

fn kind_from(code: u8) -> io::Result<FlashErrorKind> {
    Ok(match code {
        0 => FlashErrorKind::SystemDrive,
        1 => FlashErrorKind::DriveTooSmall,
        2 => FlashErrorKind::DriveNotFound,
        3 => FlashErrorKind::ImageUnreadable,
        4 => FlashErrorKind::Unsupported,
        5 => FlashErrorKind::AccessDenied,
        6 => FlashErrorKind::AccessUnavailable,
        7 => FlashErrorKind::UnmountFailed,
        8 => FlashErrorKind::WriteFailed,
        9 => FlashErrorKind::EjectFailed,
        10 => FlashErrorKind::Internal,
        11 => FlashErrorKind::VerificationFailed,
        12 => FlashErrorKind::DriveRemoved,
        13 => FlashErrorKind::CustomizationFailed,
        14 => FlashErrorKind::NotEnoughTemporarySpace,
        15 => FlashErrorKind::ConversionFailed,
        _ => return Err(invalid("unknown error kind")),
    })
}

pub fn encode_event(event: &FlashEvent) -> Vec<u8> {
    match event {
        FlashEvent::PhaseStarted(phase) => Encoder::tag(PHASE_STARTED).u8(phase_code(*phase)),
        FlashEvent::Progress {
            phase,
            bytes_done,
            bytes_total,
            elapsed,
        } => Encoder::tag(PROGRESS)
            .u8(phase_code(*phase))
            .u64(*bytes_done)
            .u64(*bytes_total)
            .u64(elapsed.as_micros().min(u64::MAX as u128) as u64),
        FlashEvent::Succeeded => Encoder::tag(SUCCEEDED),
        FlashEvent::Cancelled => Encoder::tag(CANCELLED),
        FlashEvent::Failed(error) => Encoder::tag(FAILED)
            .u8(kind_code(error.kind))
            .str(&error.detail),
    }
    .0
}

pub fn decode_event(frame: &[u8]) -> io::Result<FlashEvent> {
    let mut decoder = Decoder(frame);
    let event = match decoder.u8()? {
        PHASE_STARTED => FlashEvent::PhaseStarted(phase_from(decoder.u8()?)?),
        PROGRESS => FlashEvent::Progress {
            phase: phase_from(decoder.u8()?)?,
            bytes_done: decoder.u64()?,
            bytes_total: decoder.u64()?,
            elapsed: Duration::from_micros(decoder.u64()?),
        },
        SUCCEEDED => FlashEvent::Succeeded,
        CANCELLED => FlashEvent::Cancelled,
        FAILED => FlashEvent::Failed(FlashError {
            kind: kind_from(decoder.u8()?)?,
            detail: decoder.str()?,
        }),
        _ => return Err(invalid("unknown event")),
    };
    decoder.finish()?;

    Ok(event)
}

pub fn send_event(out: &mut dyn Write, event: &FlashEvent) -> io::Result<()> {
    write_frame(out, &encode_event(event))
}

pub fn recv_event(input: &mut dyn Read) -> io::Result<FlashEvent> {
    decode_event(&read_frame(input)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn through_a_frame(payload: &[u8]) -> io::Result<Vec<u8>> {
        let mut wire = Vec::new();
        write_frame(&mut wire, payload)?;

        read_frame(&mut wire.as_slice())
    }

    #[test]
    fn every_client_message_survives_the_wire() {
        let messages = [
            ClientMessage::Hello {
                token: "abc123".into(),
            },
            ClientMessage::Start(FlashRequest {
                image_path: PathBuf::from("C:\\Images\\Windows 11.iso"),
                drive_id: "PhysicalDrive3".into(),
                verify: true,
                customization: Customization {
                    remove_requirements: true,
                    skip_privacy_questions: true,
                    local_account_name: Some("Ada Lovelace".into()),
                    regional_settings: Some(RegionalSettings {
                        language: "it-IT".into(),
                        input_locale: "0410:00000410".into(),
                        time_zone: "W. Europe Standard Time".into(),
                    }),
                    ..Default::default()
                },
                options: Default::default(),
            }),
            ClientMessage::Start(FlashRequest {
                image_path: PathBuf::from("/images/win.iso"),
                drive_id: "d".into(),
                verify: false,
                customization: Default::default(),
                options: FlashOptions {
                    partition_scheme: PartitionScheme::Gpt,
                    volume_label: Some("MY STICK".into()),
                },
            }),
            ClientMessage::Cancel,
        ];

        for message in messages {
            let frame = through_a_frame(&encode_client(&message).unwrap()).unwrap();

            assert_eq!(decode_client(&frame).unwrap(), message);
        }
    }

    #[test]
    fn every_event_survives_the_wire() {
        let events = [
            FlashEvent::PhaseStarted(FlashPhase::Verifying),
            FlashEvent::PhaseStarted(FlashPhase::Partitioning),
            FlashEvent::PhaseStarted(FlashPhase::Formatting),
            FlashEvent::PhaseStarted(FlashPhase::Copying),
            FlashEvent::PhaseStarted(FlashPhase::Splitting),
            FlashEvent::PhaseStarted(FlashPhase::Customizing),
            FlashEvent::PhaseStarted(FlashPhase::Converting),
            FlashEvent::Progress {
                phase: FlashPhase::Writing,
                bytes_done: 7_000_000_000,
                bytes_total: 8_000_000_000,
                elapsed: Duration::from_micros(12_345_678),
            },
            FlashEvent::Succeeded,
            FlashEvent::Cancelled,
            FlashEvent::Failed(FlashError::new(FlashErrorKind::SystemDrive, "été")),
        ];

        for event in events {
            let frame = through_a_frame(&encode_event(&event)).unwrap();

            assert_eq!(decode_event(&frame).unwrap(), event);
        }
    }

    #[test]
    fn every_error_kind_has_its_own_code() {
        let kinds = [
            FlashErrorKind::SystemDrive,
            FlashErrorKind::DriveTooSmall,
            FlashErrorKind::DriveNotFound,
            FlashErrorKind::ImageUnreadable,
            FlashErrorKind::Unsupported,
            FlashErrorKind::AccessDenied,
            FlashErrorKind::AccessUnavailable,
            FlashErrorKind::UnmountFailed,
            FlashErrorKind::WriteFailed,
            FlashErrorKind::EjectFailed,
            FlashErrorKind::Internal,
            FlashErrorKind::VerificationFailed,
            FlashErrorKind::DriveRemoved,
            FlashErrorKind::CustomizationFailed,
            FlashErrorKind::NotEnoughTemporarySpace,
            FlashErrorKind::ConversionFailed,
        ];

        for kind in kinds {
            assert_eq!(kind_from(kind_code(kind)).unwrap(), kind);
        }
        let codes: std::collections::HashSet<u8> = kinds.iter().map(|k| kind_code(*k)).collect();
        assert_eq!(codes.len(), kinds.len(), "two kinds share a code");
    }

    #[test]
    fn malformed_frames_are_errors_not_panics() {
        // Oversized length, truncated payload, unknown tag, trailing bytes, bad UTF-8.
        assert!(read_frame(&mut (u32::MAX.to_le_bytes().as_slice())).is_err());
        assert!(read_frame(&mut [5u8, 0, 0, 0, 1].as_slice()).is_err());
        assert!(decode_client(&[99]).is_err());
        assert!(decode_client(&[CANCEL, 0]).is_err());
        assert!(decode_client(&[HELLO, 2, 0, 0, 0, 0xFF, 0xFE]).is_err());
        assert!(decode_client(&[HELLO, 200, 0, 0, 0, 1]).is_err());
        assert!(decode_client(&[]).is_err());
        assert!(decode_event(&[FAILED, 77, 0, 0, 0, 0]).is_err());
        assert!(write_frame(&mut Vec::new(), &vec![0; MAX_FRAME + 1]).is_err());
    }
}
