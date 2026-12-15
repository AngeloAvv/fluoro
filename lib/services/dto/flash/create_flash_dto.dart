import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';
import 'package:fluoro/services/dto/regional_settings/regional_settings_dto.dart';

part 'create_flash_dto.freezed.dart';

/// What the native core is asked to flash where. The Drive travels as its id: the core
/// looks it up again itself.
@freezed
abstract class CreateFlashDTO extends DTO with _$CreateFlashDTO {
  const CreateFlashDTO._();

  const factory CreateFlashDTO({
    required String imagePath,
    required String driveId,
    required bool verify,
    required bool removeRequirements,
    required bool removeOnlineAccount,
    required bool skipPrivacyQuestions,
    required bool disableBitLocker,

    /// The local account to create, without a password; `null` for none.
    String? localAccountName,

    /// The regional settings of the Windows user to apply; `null` for none.
    RegionalSettingsDTO? regionalSettings,

    /// `FLUORO_PARTITION_SCHEME_*`.
    required int partitionScheme,
    String? volumeLabel,
  }) = _CreateFlashDTO;
}
