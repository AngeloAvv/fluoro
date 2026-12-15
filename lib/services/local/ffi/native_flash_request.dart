import 'package:fluoro/services/local/ffi/native_regional_settings.dart';

/// Plain Dart copy of the native `FluoroFlashRequest` struct, free of any `dart:ffi` type:
/// what to flash where, and how.
///
/// [removeRequirements], [removeOnlineAccount], [skipPrivacyQuestions], [disableBitLocker]
/// and [localAccountName] (an account without a password; `null` for none) customize a
/// Windows installer; any other Image ignores them. [regionalSettings] sets the new
/// installation's language, keyboard and time zone (`null` leaves them to Setup).
/// [partitionScheme] (`FLUORO_PARTITION_SCHEME_*`) and [volumeLabel] (the Image's own when
/// `null`) apply to an `Extract` Flash only.
class NativeFlashRequest {
  final String imagePath;
  final String driveId;
  final bool verify;
  final bool removeRequirements;
  final bool removeOnlineAccount;
  final bool skipPrivacyQuestions;
  final bool disableBitLocker;
  final String? localAccountName;
  final NativeRegionalSettings? regionalSettings;
  final int partitionScheme;
  final String? volumeLabel;

  const NativeFlashRequest({
    required this.imagePath,
    required this.driveId,
    required this.verify,
    required this.removeRequirements,
    required this.removeOnlineAccount,
    required this.skipPrivacyQuestions,
    required this.disableBitLocker,
    required this.partitionScheme,
    this.localAccountName,
    this.regionalSettings,
    this.volumeLabel,
  });

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is NativeFlashRequest &&
          imagePath == other.imagePath &&
          driveId == other.driveId &&
          verify == other.verify &&
          removeRequirements == other.removeRequirements &&
          removeOnlineAccount == other.removeOnlineAccount &&
          skipPrivacyQuestions == other.skipPrivacyQuestions &&
          disableBitLocker == other.disableBitLocker &&
          localAccountName == other.localAccountName &&
          regionalSettings == other.regionalSettings &&
          partitionScheme == other.partitionScheme &&
          volumeLabel == other.volumeLabel;

  @override
  int get hashCode => Object.hash(
    imagePath,
    driveId,
    verify,
    removeRequirements,
    removeOnlineAccount,
    skipPrivacyQuestions,
    disableBitLocker,
    localAccountName,
    regionalSettings,
    partitionScheme,
    volumeLabel,
  );
}
