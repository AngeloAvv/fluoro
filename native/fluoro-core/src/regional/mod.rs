//! The regional settings of the current Windows user (language, keyboard, time zone), and where
//! they come from.
//!
//! They are *read* from the user running Fluoro, never guessed from other locales: the source is
//! a trait so that everything above it (the answer file, the Flash, the C ABI) is tested on any
//! OS with a fake, and only the Windows implementation needs a Windows machine.

#[cfg(windows)]
mod windows;

#[cfg(windows)]
pub use windows::WindowsRegionalSettingsSource;

/// What Windows Setup is told about the person installing: the format and system language, the
/// keyboard layout and the time zone.
///
/// The user interface language is deliberately absent: an answer file cannot add a language the
/// installer does not carry, and asking for one it lacks makes Setup refuse the answer file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RegionalSettings {
    /// BCP 47 tag of the user's locale, such as `it-IT`. Used for formats and the system locale.
    pub language: String,
    /// The keyboard as Windows names input locales: language id and keyboard layout id, such as
    /// `0410:00000410`.
    pub input_locale: String,
    /// The Windows time zone id, such as `W. Europe Standard Time`.
    pub time_zone: String,
}

/// Which of the three values is wrong.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionalField {
    Language,
    InputLocale,
    TimeZone,
}

/// Why a [`RegionalSettings`] cannot go into an answer file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegionalSettingsError {
    Empty(RegionalField),
    Malformed(RegionalField),
}

impl std::fmt::Display for RegionalSettingsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (what, field) = match self {
            Self::Empty(field) => ("is empty", field),
            Self::Malformed(field) => ("is not valid", field),
        };
        let field = match field {
            RegionalField::Language => "language",
            RegionalField::InputLocale => "keyboard",
            RegionalField::TimeZone => "time zone",
        };
        write!(f, "the regional {field} {what}")
    }
}

const MAX_TIME_ZONE_CHARS: usize = 128;

impl RegionalSettings {
    /// Checks the shape of each value, so that whatever the app passes in lands in the answer
    /// file as a Windows identifier and as nothing else.
    pub fn validate(&self) -> Result<(), RegionalSettingsError> {
        use RegionalField::*;
        for (field, value) in [
            (Language, &self.language),
            (InputLocale, &self.input_locale),
            (TimeZone, &self.time_zone),
        ] {
            if value.trim().is_empty() {
                return Err(RegionalSettingsError::Empty(field));
            }
        }
        if !is_language_tag(&self.language) {
            return Err(RegionalSettingsError::Malformed(Language));
        }
        if !is_input_locale(&self.input_locale) {
            return Err(RegionalSettingsError::Malformed(InputLocale));
        }
        if self.time_zone.chars().count() > MAX_TIME_ZONE_CHARS
            || self.time_zone.chars().any(char::is_control)
            || self.time_zone != self.time_zone.trim()
        {
            return Err(RegionalSettingsError::Malformed(TimeZone));
        }

        Ok(())
    }
}

/// `it`, `it-IT`, `zh-Hans-CN`: ASCII letters and digits in dash separated parts of 1 to 8.
fn is_language_tag(tag: &str) -> bool {
    tag.len() <= 35
        && tag.split('-').all(|part| {
            (1..=8).contains(&part.len()) && part.chars().all(|c| c.is_ascii_alphanumeric())
        })
}

/// `0410:00000410`: four then eight hexadecimal digits.
fn is_input_locale(value: &str) -> bool {
    let Some((language, layout)) = value.split_once(':') else {
        return false;
    };
    let hex = |part: &str, length: usize| {
        part.len() == length && part.chars().all(|c| c.is_ascii_hexdigit())
    };

    hex(language, 4) && hex(layout, 8)
}

/// Why the current user's regional settings could not be read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegionalSettingsReadError {
    /// Fluoro does not run on Windows: there is no Windows user to read.
    Unsupported,
    /// Windows refused or returned nothing usable.
    Failed(String),
}

impl std::fmt::Display for RegionalSettingsReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unsupported => f.write_str("regional settings can only be read on Windows"),
            Self::Failed(detail) => write!(f, "cannot read the regional settings: {detail}"),
        }
    }
}

impl std::error::Error for RegionalSettingsReadError {}

/// Where the current user's regional settings are read from.
pub trait RegionalSettingsSource: Send + Sync {
    fn current(&self) -> Result<RegionalSettings, RegionalSettingsReadError>;
}

/// A source with fixed values, for tests and for hosts without regional settings.
#[derive(Debug, Clone)]
pub struct FakeRegionalSettingsSource(pub Result<RegionalSettings, RegionalSettingsReadError>);

impl RegionalSettingsSource for FakeRegionalSettingsSource {
    fn current(&self) -> Result<RegionalSettings, RegionalSettingsReadError> {
        self.0.clone()
    }
}

/// The source of the OS Fluoro runs on: the current Windows user on Windows, nothing elsewhere.
pub fn platform_regional_settings_source() -> Box<dyn RegionalSettingsSource> {
    #[cfg(windows)]
    {
        Box::new(WindowsRegionalSettingsSource)
    }
    #[cfg(not(windows))]
    {
        Box::new(FakeRegionalSettingsSource(Err(
            RegionalSettingsReadError::Unsupported,
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn italian() -> RegionalSettings {
        RegionalSettings {
            language: "it-IT".into(),
            input_locale: "0410:00000410".into(),
            time_zone: "W. Europe Standard Time".into(),
        }
    }

    #[test]
    fn real_windows_values_are_valid() {
        assert_eq!(italian().validate(), Ok(()));
        for (language, input, zone) in [
            ("en", "0409:00020409", "Pacific Standard Time"),
            ("zh-Hans-CN", "0804:00000804", "China Standard Time"),
            ("pt-BR", "0416:00000416", "E. South America Standard Time"),
        ] {
            let settings = RegionalSettings {
                language: language.into(),
                input_locale: input.into(),
                time_zone: zone.into(),
            };
            assert_eq!(settings.validate(), Ok(()), "{language}");
        }
    }

    #[test]
    fn empty_and_malformed_values_are_refused_per_field() {
        use RegionalField::*;
        let with = |f: &dyn Fn(&mut RegionalSettings)| {
            let mut settings = italian();
            f(&mut settings);
            settings.validate()
        };
        assert_eq!(
            with(&|s| s.language.clear()),
            Err(RegionalSettingsError::Empty(Language))
        );
        assert_eq!(
            with(&|s| s.input_locale = " ".into()),
            Err(RegionalSettingsError::Empty(InputLocale))
        );
        assert_eq!(
            with(&|s| s.time_zone.clear()),
            Err(RegionalSettingsError::Empty(TimeZone))
        );
        assert_eq!(
            with(&|s| s.language = "it_IT</UserLocale>".into()),
            Err(RegionalSettingsError::Malformed(Language))
        );
        assert_eq!(
            with(&|s| s.input_locale = "it-IT".into()),
            Err(RegionalSettingsError::Malformed(InputLocale))
        );
        assert_eq!(
            with(&|s| s.input_locale = "0410:0000041".into()),
            Err(RegionalSettingsError::Malformed(InputLocale))
        );
        assert_eq!(
            with(&|s| s.time_zone = "UTC\n".into()),
            Err(RegionalSettingsError::Malformed(TimeZone))
        );
    }

    #[test]
    fn a_fake_source_returns_what_it_was_given_and_other_hosts_have_none() {
        let fake = FakeRegionalSettingsSource(Ok(italian()));
        assert_eq!(fake.current(), Ok(italian()));
        #[cfg(not(windows))]
        assert_eq!(
            platform_regional_settings_source().current(),
            Err(RegionalSettingsReadError::Unsupported)
        );
    }
}
