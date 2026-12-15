import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';

part 'customization_dto.freezed.dart';

/// The Customization as it is stored between launches.
@freezed
abstract class CustomizationDTO extends DTO with _$CustomizationDTO {
  const CustomizationDTO._();

  const factory CustomizationDTO({
    required bool removeRequirements,
    required bool removeOnlineAccount,
    required bool skipPrivacyQuestions,
    required bool disableBitLocker,
    required bool createLocalAccount,
    required String localAccountName,
    required bool applyRegionalSettings,
  }) = _CustomizationDTO;
}
