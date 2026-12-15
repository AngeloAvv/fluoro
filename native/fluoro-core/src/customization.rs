//! Customization of a Windows installer: what the user chose to change in Windows Setup, and the
//! `unattend.xml` answer file that makes Setup do it.
//!
//! The answer file goes where Windows Setup looks for it, during an `Extract` Flash (it never
//! applies to a `Raw` Flash). Windows Setup only reads it from these places:
//!
//! - when it has a `windowsPE` pass (the requirements bypass), it is `Autounattend.xml` at the
//!   root of the Windows Setup image of `sources/boot.wim`: the only place WinPE searches for
//!   that pass. Setup then caches it to `%WINDIR%\Panther\unattend.xml` for the later passes;
//! - otherwise it is `sources/$OEM$/$$/Panther/unattend.xml` on the media, which Setup copies
//!   into `%WINDIR%` during file copy, where the `specialize` and `oobeSystem` passes read it.
//!   `boot.wim` is then left alone.

use crate::regional::{RegionalSettings, RegionalSettingsError};

/// Where the answer file goes in the Setup image of the boot WIM when it has a `windowsPE`
/// pass: WinPE reads `Autounattend.xml` from the root of its system drive.
pub const SETUP_IMAGE_ANSWER_PATH: &str = "\\Autounattend.xml";

/// Where the answer file goes on the media when it has no `windowsPE` pass: Setup copies
/// `sources\$OEM$\$$\*` into `%WINDIR%` while it copies the files, so the file ends up as
/// `%WINDIR%\Panther\unattend.xml`.
pub const MEDIA_ANSWER_PATH: [&str; 5] = ["sources", "$OEM$", "$$", "Panther", "unattend.xml"];

/// Where a Customization's answer file is placed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnswerFilePlacement {
    /// In the Windows Setup image of `sources/boot.wim`, as [`SETUP_IMAGE_ANSWER_PATH`].
    SetupImage,
    /// On the media, as [`MEDIA_ANSWER_PATH`].
    Media,
}

/// The options of a Customization. All off means a stock installer: no answer file at all.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Customization {
    /// Setup no longer stops on TPM 2.0, Secure Boot and 4 GB RAM requirements.
    pub remove_requirements: bool,
    /// Setup no longer insists on an online Microsoft account.
    pub remove_online_account: bool,
    /// Windows no longer asks the privacy and data collection questions on first start.
    pub skip_privacy_questions: bool,
    /// Windows no longer turns on BitLocker device encryption by itself.
    pub disable_bitlocker: bool,
    /// The name of a local account to create. It has no password: Windows asks for one the
    /// first time the account signs in. See [`validate_local_account_name`].
    pub local_account_name: Option<String>,
    /// The regional settings of the Windows user running Fluoro, applied to the new
    /// installation: locale, keyboard and time zone. Present only when asked for; the values are
    /// read from the user by the caller, never defaulted here.
    pub regional_settings: Option<RegionalSettings>,
}

/// Why a Customization cannot be applied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CustomizationError {
    AccountName(AccountNameError),
    RegionalSettings(RegionalSettingsError),
}

impl std::fmt::Display for CustomizationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AccountName(error) => error.fmt(f),
            Self::RegionalSettings(error) => error.fmt(f),
        }
    }
}

/// Longest local user name Windows accepts.
const MAX_ACCOUNT_NAME_CHARS: usize = 20;
/// Characters a Windows local user name cannot contain (besides control characters).
const FORBIDDEN_ACCOUNT_CHARS: &str = "\"/\\[]:;|=,+*?<>@";
/// Accounts every Windows already has: creating one of these again fails Setup.
const RESERVED_ACCOUNT_NAMES: [&str; 6] = [
    "administrator",
    "guest",
    "defaultaccount",
    "wdagutilityaccount",
    "system",
    "none",
];

/// Why a name cannot be a Windows local user name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountNameError {
    Empty,
    TooLong,
    ForbiddenCharacter,
    /// Leading or trailing space, trailing period, or nothing but periods and spaces.
    BadEdges,
    Reserved,
}

impl std::fmt::Display for AccountNameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::Empty => "the local account name is empty",
            Self::TooLong => "the local account name is longer than 20 characters",
            Self::ForbiddenCharacter => {
                "the local account name contains a character Windows refuses"
            }
            Self::BadEdges => "the local account name starts or ends with a space or a period",
            Self::Reserved => "the local account name is taken by a built-in Windows account",
        })
    }
}

/// Checks a name against the Windows user name rules: 1 to 20 characters, none of
/// `" / \ [ ] : ; | = , + * ? < > @` nor control characters, no leading or trailing space,
/// no trailing period, and not the name of a built-in account.
pub fn validate_local_account_name(name: &str) -> Result<(), AccountNameError> {
    if name.is_empty() {
        return Err(AccountNameError::Empty);
    }
    if name.chars().count() > MAX_ACCOUNT_NAME_CHARS {
        return Err(AccountNameError::TooLong);
    }
    if name
        .chars()
        .any(|c| c.is_control() || FORBIDDEN_ACCOUNT_CHARS.contains(c))
    {
        return Err(AccountNameError::ForbiddenCharacter);
    }
    if name.starts_with(' ') || name.ends_with(' ') || name.ends_with('.') {
        return Err(AccountNameError::BadEdges);
    }
    if RESERVED_ACCOUNT_NAMES.contains(&name.to_lowercase().as_str()) {
        return Err(AccountNameError::Reserved);
    }

    Ok(())
}

/// The architectures a Windows installer can target. Setup ignores a component for another
/// architecture, so the answer file carries one per architecture instead of guessing.
const ARCHITECTURES: [&str; 3] = ["amd64", "x86", "arm64"];

/// The flags that cross the C ABI and the helper pipe as one bit set.
const REMOVE_REQUIREMENTS: u8 = 1;
const REMOVE_ONLINE_ACCOUNT: u8 = 2;
const SKIP_PRIVACY_QUESTIONS: u8 = 4;
const DISABLE_BITLOCKER: u8 = 8;
const KNOWN_BITS: u8 = 0b1111;

impl Customization {
    /// Nothing is selected: the installer is flashed as it is.
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// The yes/no options as the bit set that crosses the C ABI and the helper pipe. The local
    /// account name travels on its own.
    pub fn bits(&self) -> u8 {
        [
            (self.remove_requirements, REMOVE_REQUIREMENTS),
            (self.remove_online_account, REMOVE_ONLINE_ACCOUNT),
            (self.skip_privacy_questions, SKIP_PRIVACY_QUESTIONS),
            (self.disable_bitlocker, DISABLE_BITLOCKER),
        ]
        .into_iter()
        .filter(|(on, _)| *on)
        .fold(0, |bits, (_, bit)| bits | bit)
    }

    /// The inverse of [`bits`](Self::bits), without a local account; `None` when a bit this
    /// version does not know is set.
    pub fn from_bits(bits: u8) -> Option<Self> {
        (bits & !KNOWN_BITS == 0).then_some(Self {
            remove_requirements: bits & REMOVE_REQUIREMENTS != 0,
            remove_online_account: bits & REMOVE_ONLINE_ACCOUNT != 0,
            skip_privacy_questions: bits & SKIP_PRIVACY_QUESTIONS != 0,
            disable_bitlocker: bits & DISABLE_BITLOCKER != 0,
            local_account_name: None,
            regional_settings: None,
        })
    }

    /// Whether every option is usable: the local account name is a valid one and the regional
    /// settings are Windows identifiers.
    pub fn validate(&self) -> Result<(), CustomizationError> {
        if let Some(name) = &self.local_account_name {
            validate_local_account_name(name).map_err(CustomizationError::AccountName)?;
        }
        if let Some(regional) = &self.regional_settings {
            regional
                .validate()
                .map_err(CustomizationError::RegionalSettings)?;
        }

        Ok(())
    }

    /// Where the answer file of these options goes, `None` when nothing is selected. A
    /// `windowsPE` pass can only be read from the boot image; everything else from the media.
    pub fn placement(&self) -> Option<AnswerFilePlacement> {
        if self.is_empty() {
            None
        } else if self.remove_requirements {
            Some(AnswerFilePlacement::SetupImage)
        } else {
            Some(AnswerFilePlacement::Media)
        }
    }

    /// The answer file for these options, `None` when nothing is selected.
    pub fn unattend_xml(&self) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        // Each pass collects what it must run and what it must set; a new option adds to the
        // pass it belongs to.
        let mut pe = Vec::new();
        if self.remove_requirements {
            for check in ["BypassTPMCheck", "BypassSecureBootCheck", "BypassRAMCheck"] {
                pe.push(format!(
                    "reg add HKLM\\SYSTEM\\Setup\\LabConfig /v {check} /t REG_DWORD /d 1 /f"
                ));
            }
        }
        let mut specialize = Vec::new();
        if self.remove_online_account {
            specialize.push(
                "reg add HKLM\\SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\OOBE \
                 /v BypassNRO /t REG_DWORD /d 1 /f"
                    .to_string(),
            );
        }
        if self.disable_bitlocker {
            specialize.push(
                "reg add HKLM\\SYSTEM\\CurrentControlSet\\Control\\BitLocker \
                 /v PreventDeviceEncryption /t REG_DWORD /d 1 /f"
                    .to_string(),
            );
        }
        let oobe = self.oobe_system();
        let international = self.international();

        let mut xml = String::from(
            "<?xml version=\"1.0\" encoding=\"utf-8\"?>\r\n\
             <unattend xmlns=\"urn:schemas-microsoft-com:unattend\">\r\n",
        );
        if !pe.is_empty() {
            // Setup stops to ask for a product key once it has an answer file without one;
            // an empty key (and the EULA the user is shown no more) lets it carry on.
            let body = format!(
                "      <UserData>\r\n        <AcceptEula>true</AcceptEula>\r\n        \
                 <ProductKey>\r\n          <Key />\r\n        </ProductKey>\r\n      \
                 </UserData>\r\n{}",
                run_all(&pe)
            );
            xml.push_str(&pass("windowsPE", "Microsoft-Windows-Setup", &body));
        }
        if !specialize.is_empty() {
            xml.push_str(&pass(
                "specialize",
                "Microsoft-Windows-Deployment",
                &run_all(&specialize),
            ));
        }
        if !oobe.is_empty() || !international.is_empty() {
            xml.push_str(&pass_of(
                "oobeSystem",
                &[
                    ("Microsoft-Windows-Shell-Setup", &oobe),
                    ("Microsoft-Windows-International-Core", &international),
                ],
            ));
        }
        xml.push_str("</unattend>\r\n");

        Some(xml)
    }

    /// The regional settings of the `oobeSystem` International-Core component: the keyboard and
    /// the locale (formats and system language). The installer's own display language stays.
    fn international(&self) -> String {
        let Some(regional) = &self.regional_settings else {
            return String::new();
        };
        let input_locale = escape_xml(&regional.input_locale);
        let language = escape_xml(&regional.language);

        format!(
            "      <InputLocale>{input_locale}</InputLocale>\r\n      \
             <SystemLocale>{language}</SystemLocale>\r\n      \
             <UserLocale>{language}</UserLocale>\r\n"
        )
    }

    /// The `oobeSystem` settings: the first-start screens, the local account and the time zone.
    fn oobe_system(&self) -> String {
        let account = self.local_account_name.is_some();
        // The screens that would ask for what the Customization already answers.
        let no_online_account = self.remove_online_account || account;
        let mut oobe = String::new();
        if no_online_account || self.skip_privacy_questions {
            oobe.push_str("        <HideEULAPage>true</HideEULAPage>\r\n");
        }
        if account {
            oobe.push_str("        <HideLocalAccountScreen>true</HideLocalAccountScreen>\r\n");
        }
        if no_online_account {
            oobe.push_str("        <HideOnlineAccountScreens>true</HideOnlineAccountScreens>\r\n");
            // Without it "Let's connect you to a network" appears when no cable is plugged.
            oobe.push_str("        <HideWirelessSetupInOOBE>true</HideWirelessSetupInOOBE>\r\n");
        }
        if self.skip_privacy_questions {
            // 3: do not configure the protection settings, which skips the privacy page.
            oobe.push_str("        <ProtectYourPC>3</ProtectYourPC>\r\n");
        }
        let mut body = String::new();
        if let Some(regional) = &self.regional_settings {
            body.push_str(&format!(
                "      <TimeZone>{}</TimeZone>\r\n",
                escape_xml(&regional.time_zone)
            ));
        }
        if !oobe.is_empty() {
            body.push_str(&format!("      <OOBE>\r\n{oobe}      </OOBE>\r\n"));
        }
        if let Some(name) = &self.local_account_name {
            let name = escape_xml(name);
            body.push_str(&format!(
                "      <UserAccounts>\r\n        <LocalAccounts>\r\n          \
                 <LocalAccount wcm:action=\"add\">\r\n            <Name>{name}</Name>\r\n            \
                 <DisplayName>{name}</DisplayName>\r\n            \
                 <Group>Administrators;Power Users</Group>\r\n            \
                 <Password>\r\n              <Value>{EMPTY_PASSWORD}</Value>\r\n              \
                 <PlainText>false</PlainText>\r\n            </Password>\r\n          \
                 </LocalAccount>\r\n        </LocalAccounts>\r\n      </UserAccounts>\r\n"
            ));
            // The password is empty (Fluoro never handles one): Windows is told to ask for a
            // new one the first time the account signs in, and that must not expire meanwhile.
            body.push_str(&format!(
                "      <FirstLogonCommands>\r\n        \
                 <SynchronousCommand wcm:action=\"add\">\r\n          <Order>1</Order>\r\n          \
                 <CommandLine>net user \"{name}\" /logonpasswordchg:yes</CommandLine>\r\n        \
                 </SynchronousCommand>\r\n        \
                 <SynchronousCommand wcm:action=\"add\">\r\n          <Order>2</Order>\r\n          \
                 <CommandLine>net accounts /maxpwage:unlimited</CommandLine>\r\n        \
                 </SynchronousCommand>\r\n      </FirstLogonCommands>\r\n"
            ));
        }

        body
    }
}

/// An empty password the way an answer file spells it: the Base64 of the UTF-16 string
/// "Password": Windows stores every password it is given with that suffix, so a password
/// that is just the suffix is an empty one.
const EMPTY_PASSWORD: &str = "UABhAHMAcwB3AG8AcgBkAA==";

/// Text for an XML element: the five characters XML reserves.
fn escape_xml(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

fn run_all(commands: &[String]) -> String {
    let mut xml = String::from("      <RunSynchronous>\r\n");
    for (i, command) in commands.iter().enumerate() {
        xml.push_str(&format!(
            "        <RunSynchronousCommand wcm:action=\"add\">\r\n          \
             <Order>{}</Order>\r\n          <Path>{command}</Path>\r\n        \
             </RunSynchronousCommand>\r\n",
            i + 1
        ));
    }
    xml.push_str("      </RunSynchronous>\r\n");

    xml
}

fn pass(name: &str, component: &str, body: &str) -> String {
    pass_of(name, &[(component, body)])
}

/// One `settings` pass with, for every architecture, each of the components whose body is not
/// empty.
fn pass_of(name: &str, components: &[(&str, &str)]) -> String {
    let mut xml = format!("  <settings pass=\"{name}\">\r\n");
    for architecture in ARCHITECTURES {
        for (component, body) in components.iter().filter(|(_, body)| !body.is_empty()) {
            xml.push_str(&format!(
                "    <component name=\"{component}\" processorArchitecture=\"{architecture}\" \
                 publicKeyToken=\"31bf3856ad364e35\" language=\"neutral\" \
                 versionScope=\"nonSxS\" \
                 xmlns:wcm=\"http://schemas.microsoft.com/WMIConfig/2002/State\" \
                 xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\">\r\n{body}    \
                 </component>\r\n"
            ));
        }
    }
    xml.push_str("  </settings>\r\n");

    xml
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_selected_means_no_answer_file() {
        assert_eq!(Customization::default().unattend_xml(), None);
        assert!(Customization::default().is_empty());
    }

    #[test]
    fn the_bit_set_round_trips_and_refuses_unknown_bits() {
        for bits in 0..16 {
            assert_eq!(Customization::from_bits(bits).unwrap().bits(), bits);
        }
        assert_eq!(Customization::from_bits(16), None);
    }

    #[test]
    fn requirements_alone_only_touch_the_lab_config() {
        let xml = Customization {
            remove_requirements: true,
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        for key in ["BypassTPMCheck", "BypassSecureBootCheck", "BypassRAMCheck"] {
            assert!(xml.contains(key), "{key}");
        }
        assert!(xml.contains("windowsPE"));
        assert!(!xml.contains("BypassNRO"));
        assert!(!xml.contains("HideOnlineAccountScreens"));
        assert!(!xml.contains("specialize"));
    }

    #[test]
    fn online_account_alone_leaves_the_requirements() {
        let xml = Customization {
            remove_online_account: true,
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        assert!(xml.contains("BypassNRO"));
        assert!(xml.contains("HideOnlineAccountScreens"));
        assert!(!xml.contains("LabConfig"));
        assert!(!xml.contains("windowsPE"));
    }

    #[test]
    fn every_architecture_is_covered_and_the_xml_is_balanced() {
        let xml = Customization {
            remove_requirements: true,
            remove_online_account: true,
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        for architecture in ARCHITECTURES {
            assert!(xml.contains(&format!("processorArchitecture=\"{architecture}\"")));
        }
        for tag in [
            "settings",
            "component",
            "RunSynchronous",
            "RunSynchronousCommand",
        ] {
            assert_eq!(
                xml.matches(&format!("<{tag} ")).count() + xml.matches(&format!("<{tag}>")).count(),
                xml.matches(&format!("</{tag}>")).count(),
                "{tag}"
            );
        }
    }

    #[test]
    fn a_requirements_bypass_is_a_windows_pe_pass_that_accepts_an_empty_product_key() {
        let xml = Customization {
            remove_requirements: true,
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        assert!(xml.contains("<AcceptEula>true</AcceptEula>"));
        assert!(xml.contains("<Key />"));
    }

    #[test]
    fn the_windows_pe_pass_decides_where_the_answer_file_goes() {
        let place = |c: Customization| c.placement();
        assert_eq!(place(Customization::default()), None);
        assert_eq!(
            place(Customization {
                remove_requirements: true,
                ..Default::default()
            }),
            Some(AnswerFilePlacement::SetupImage)
        );
        for other in [
            Customization {
                remove_online_account: true,
                ..Default::default()
            },
            Customization {
                local_account_name: Some("Ada".into()),
                ..Default::default()
            },
            Customization {
                disable_bitlocker: true,
                ..Default::default()
            },
        ] {
            assert_eq!(place(other), Some(AnswerFilePlacement::Media));
        }
    }

    #[test]
    fn privacy_alone_only_skips_the_privacy_questions() {
        let xml = Customization {
            skip_privacy_questions: true,
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        assert!(xml.contains("<ProtectYourPC>3</ProtectYourPC>"));
        assert!(xml.contains("oobeSystem"));
        assert!(!xml.contains("HideOnlineAccountScreens"));
        assert!(!xml.contains("LabConfig"));
        assert!(!xml.contains("PreventDeviceEncryption"));
        assert!(!xml.contains("UserAccounts"));
    }

    #[test]
    fn bitlocker_alone_only_prevents_device_encryption() {
        let xml = Customization {
            disable_bitlocker: true,
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        assert!(xml.contains("PreventDeviceEncryption"));
        assert!(xml.contains("/d 1 /f"));
        assert!(xml.contains("specialize"));
        assert!(!xml.contains("oobeSystem"));
        assert!(!xml.contains("ProtectYourPC"));
    }

    #[test]
    fn a_local_account_has_a_name_in_the_administrators_group_and_no_password() {
        let xml = Customization {
            local_account_name: Some("Ada".into()),
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        assert!(xml.contains("<Name>Ada</Name>"));
        assert!(xml.contains("<Group>Administrators;Power Users</Group>"));
        assert!(xml.contains("net user \"Ada\" /logonpasswordchg:yes"));
        assert!(xml.contains("net accounts /maxpwage:unlimited"));
        // An empty password, never a typed one.
        assert!(xml.contains("<Value>UABhAHMAcwB3AG8AcgBkAA==</Value>"));
        assert!(xml.contains("<PlainText>false</PlainText>"));
        // The screens a local account makes pointless are hidden.
        for hidden in [
            "HideLocalAccountScreen",
            "HideOnlineAccountScreens",
            "HideEULAPage",
            "HideWirelessSetupInOOBE",
        ] {
            assert!(xml.contains(hidden), "{hidden}");
        }
    }

    #[test]
    fn the_account_name_is_escaped_in_the_answer_file() {
        let xml = Customization {
            local_account_name: Some("R&D'x".into()),
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        assert!(xml.contains("<Name>R&amp;D&apos;x</Name>"));
        assert!(!xml.contains("R&D"));
    }

    #[test]
    fn every_option_together_is_one_balanced_oobe_component() {
        let xml = Customization {
            remove_requirements: true,
            remove_online_account: true,
            skip_privacy_questions: true,
            disable_bitlocker: true,
            local_account_name: Some("Ada".into()),
            regional_settings: Some(italian()),
        }
        .unattend_xml()
        .unwrap();

        for tag in ["OOBE", "UserAccounts", "FirstLogonCommands", "settings"] {
            assert_eq!(
                xml.matches(&format!("<{tag}>")).count() + xml.matches(&format!("<{tag} ")).count(),
                xml.matches(&format!("</{tag}>")).count(),
                "{tag}"
            );
        }
        assert_eq!(xml.matches("<OOBE>").count(), 3, "one per architecture");
    }

    #[test]
    fn valid_and_invalid_account_names() {
        for good in [
            "Ada",
            "ada lovelace",
            "a",
            "user.name",
            "Ünïcode",
            "twenty-chars-exactly",
        ] {
            assert_eq!(validate_local_account_name(good), Ok(()), "{good}");
        }
        let cases = [
            ("", AccountNameError::Empty),
            ("a-name-over-twenty-characters", AccountNameError::TooLong),
            ("a/b", AccountNameError::ForbiddenCharacter),
            ("a\\b", AccountNameError::ForbiddenCharacter),
            ("a\"b", AccountNameError::ForbiddenCharacter),
            ("a@b", AccountNameError::ForbiddenCharacter),
            ("a\tb", AccountNameError::ForbiddenCharacter),
            (" ada", AccountNameError::BadEdges),
            ("ada ", AccountNameError::BadEdges),
            ("ada.", AccountNameError::BadEdges),
            ("...", AccountNameError::BadEdges),
            ("Administrator", AccountNameError::Reserved),
            ("GUEST", AccountNameError::Reserved),
        ];
        for (name, error) in cases {
            assert_eq!(validate_local_account_name(name), Err(error), "{name:?}");
        }
    }

    #[test]
    fn validate_only_looks_at_the_account_name() {
        assert_eq!(Customization::default().validate(), Ok(()));
        let bad = Customization {
            local_account_name: Some("a/b".into()),
            ..Default::default()
        };
        assert_eq!(
            bad.validate(),
            Err(CustomizationError::AccountName(
                AccountNameError::ForbiddenCharacter
            ))
        );
    }

    fn italian() -> RegionalSettings {
        RegionalSettings {
            language: "it-IT".into(),
            input_locale: "0410:00000410".into(),
            time_zone: "W. Europe Standard Time".into(),
        }
    }

    #[test]
    fn regional_settings_alone_set_the_locale_the_keyboard_and_the_time_zone() {
        let xml = Customization {
            regional_settings: Some(italian()),
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        assert!(xml.contains("<InputLocale>0410:00000410</InputLocale>"));
        assert!(xml.contains("<SystemLocale>it-IT</SystemLocale>"));
        assert!(xml.contains("<UserLocale>it-IT</UserLocale>"));
        assert!(xml.contains("<TimeZone>W. Europe Standard Time</TimeZone>"));
        assert!(xml.contains("name=\"Microsoft-Windows-International-Core\""));
        assert!(xml.contains("<settings pass=\"oobeSystem\">"));
        // The display language is the installer's own: no UILanguage is asked for.
        assert!(!xml.contains("UILanguage"));
        for untouched in [
            "windowsPE",
            "specialize",
            "LabConfig",
            "UserAccounts",
            "<OOBE>",
        ] {
            assert!(!xml.contains(untouched), "{untouched}");
        }
        for architecture in ARCHITECTURES {
            assert!(xml.contains(&format!(
                "name=\"Microsoft-Windows-International-Core\" \
                 processorArchitecture=\"{architecture}\""
            )));
        }
    }

    #[test]
    fn regional_settings_sit_beside_the_other_oobe_options_in_balanced_components() {
        let xml = Customization {
            skip_privacy_questions: true,
            regional_settings: Some(italian()),
            ..Default::default()
        }
        .unattend_xml()
        .unwrap();

        assert!(xml.contains("<ProtectYourPC>3</ProtectYourPC>"));
        assert!(xml.contains("<TimeZone>"));
        assert_eq!(
            xml.matches("<component ").count(),
            xml.matches("</component>").count()
        );
        assert_eq!(
            xml.matches("<component ").count(),
            6,
            "two per architecture"
        );
        assert_eq!(xml.matches("<settings ").count(), 1);
    }

    #[test]
    fn regional_values_are_escaped_and_bad_ones_fail_validation() {
        let mut settings = italian();
        settings.time_zone = "R&D <Zone>".into();
        let customization = Customization {
            regional_settings: Some(settings),
            ..Default::default()
        };
        assert!(customization
            .unattend_xml()
            .unwrap()
            .contains("<TimeZone>R&amp;D &lt;Zone&gt;</TimeZone>"));

        let mut bad = italian();
        bad.input_locale = "not a keyboard".into();
        let customization = Customization {
            regional_settings: Some(bad),
            ..Default::default()
        };
        assert_eq!(
            customization.validate(),
            Err(CustomizationError::RegionalSettings(
                RegionalSettingsError::Malformed(crate::regional::RegionalField::InputLocale)
            ))
        );
    }
}
