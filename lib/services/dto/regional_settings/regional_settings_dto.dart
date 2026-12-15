import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';

part 'regional_settings_dto.freezed.dart';

/// The regional settings of the current Windows user, as the native core reads them, and as a
/// Flash hands them back to it.
@freezed
abstract class RegionalSettingsDTO extends DTO with _$RegionalSettingsDTO {
  const RegionalSettingsDTO._();

  const factory RegionalSettingsDTO({
    required String language,
    required String inputLocale,
    required String timeZone,
  }) = _RegionalSettingsDTO;
}
