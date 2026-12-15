//! Reads the current Windows user's regional settings. Only compiled on Windows and not run by
//! the Linux test suite: it is type-checked for `x86_64-pc-windows-gnu` and meant for the manual
//! Windows pass.
//!
//! Fluoro itself runs as the signed-in user (only the helper is elevated), so these calls see
//! that user's settings.

use super::{RegionalSettings, RegionalSettingsReadError, RegionalSettingsSource};
use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
use windows_sys::Win32::System::Time::{GetDynamicTimeZoneInformation, TIME_ZONE_ID_INVALID};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, GetKeyboardLayoutNameW};

/// `LOCALE_NAME_MAX_LENGTH`: a locale name and its NUL.
const LOCALE_NAME_MAX_LENGTH: usize = 85;

/// `KL_NAMELENGTH`: the keyboard layout id is 8 hexadecimal digits and a NUL.
const KEYBOARD_LAYOUT_NAME_LENGTH: usize = 9;

pub struct WindowsRegionalSettingsSource;

impl RegionalSettingsSource for WindowsRegionalSettingsSource {
    fn current(&self) -> Result<RegionalSettings, RegionalSettingsReadError> {
        Ok(RegionalSettings {
            language: language()?,
            input_locale: input_locale()?,
            time_zone: time_zone()?,
        })
    }
}

fn failed(what: &str) -> RegionalSettingsReadError {
    RegionalSettingsReadError::Failed(format!("{what}: {}", std::io::Error::last_os_error()))
}

fn from_wide(buffer: &[u16]) -> String {
    let length = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());

    String::from_utf16_lossy(&buffer[..length])
}

/// The user's locale name, e.g. `it-IT`.
fn language() -> Result<String, RegionalSettingsReadError> {
    let mut buffer = [0u16; LOCALE_NAME_MAX_LENGTH];
    // SAFETY: the buffer is writable for the length passed.
    let written = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    if written <= 0 {
        return Err(failed("cannot read the user locale"));
    }

    Ok(from_wide(&buffer))
}

/// The active keyboard as `<language id>:<layout id>`, the way an answer file names it.
fn input_locale() -> Result<String, RegionalSettingsReadError> {
    let mut layout = [0u16; KEYBOARD_LAYOUT_NAME_LENGTH];
    // SAFETY: the buffer holds KL_NAMELENGTH characters, as the call requires.
    if unsafe { GetKeyboardLayoutNameW(layout.as_mut_ptr()) } == 0 {
        return Err(failed("cannot read the keyboard layout"));
    }
    // SAFETY: no arguments to get wrong; 0 is the calling thread.
    let handle = unsafe { GetKeyboardLayout(0) } as usize;
    let language_id = handle & 0xFFFF;

    Ok(format!("{language_id:04X}:{}", from_wide(&layout)))
}

/// The user's time zone id, e.g. `W. Europe Standard Time`.
fn time_zone() -> Result<String, RegionalSettingsReadError> {
    // SAFETY: an all-zero DYNAMIC_TIME_ZONE_INFORMATION is a valid value to be overwritten.
    let mut information = unsafe { std::mem::zeroed() };
    // SAFETY: the pointer is to a live, writable structure.
    if unsafe { GetDynamicTimeZoneInformation(&mut information) } == TIME_ZONE_ID_INVALID {
        return Err(failed("cannot read the time zone"));
    }

    Ok(from_wide(&information.TimeZoneKeyName))
}
