import 'package:freezed_annotation/freezed_annotation.dart';

part 'regional_settings.freezed.dart';

/// The regional settings of the Windows user running Fluoro: what the new installation is set
/// up with when the user asks for them.
@freezed
abstract class RegionalSettings with _$RegionalSettings {
  const RegionalSettings._();

  const factory RegionalSettings({
    /// The user's locale, as a language tag such as `it-IT`.
    required String language,

    /// The keyboard, as Windows names an input locale: `0410:00000410`.
    required String inputLocale,

    /// The Windows time zone id, such as `W. Europe Standard Time`.
    required String timeZone,
  }) = _RegionalSettings;
}
