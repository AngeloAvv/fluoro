import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// Why a Flash did not complete.
enum FlashErrorReason {
  systemDrive,
  driveTooSmall,
  driveNotFound,
  imageUnreadable,
  unsupported,
  accessDenied,
  accessUnavailable,
  unmountFailed,
  writeFailed,
  driveRemoved,
  verificationFailed,
  ejectFailed,
  customizationFailed,
  notEnoughTemporarySpace,
  conversionFailed,
  cancelled,
  internal,
}

class FlashError extends LocalizedError {
  final FlashErrorReason reason;

  FlashError(this.reason);

  @override
  String? localizedString(BuildContext context) => switch (reason) {
    FlashErrorReason.systemDrive => context.l10n?.error_flash_system_drive,
    FlashErrorReason.driveTooSmall => context.l10n?.error_flash_drive_too_small,
    FlashErrorReason.driveNotFound => context.l10n?.error_flash_drive_not_found,
    FlashErrorReason.imageUnreadable =>
      context.l10n?.error_flash_image_unreadable,
    FlashErrorReason.unsupported => context.l10n?.error_flash_unsupported,
    FlashErrorReason.accessDenied => context.l10n?.error_flash_access_denied,
    FlashErrorReason.accessUnavailable =>
      context.l10n?.error_flash_access_unavailable,
    FlashErrorReason.unmountFailed => context.l10n?.error_flash_unmount_failed,
    FlashErrorReason.writeFailed => context.l10n?.error_flash_write_failed,
    FlashErrorReason.driveRemoved => context.l10n?.error_flash_drive_removed,
    FlashErrorReason.verificationFailed =>
      context.l10n?.error_flash_verification_failed,
    FlashErrorReason.ejectFailed => context.l10n?.error_flash_eject_failed,
    FlashErrorReason.customizationFailed =>
      context.l10n?.error_flash_customization_failed,
    FlashErrorReason.notEnoughTemporarySpace =>
      context.l10n?.error_flash_not_enough_temporary_space,
    FlashErrorReason.conversionFailed =>
      context.l10n?.error_flash_conversion_failed,
    FlashErrorReason.cancelled => context.l10n?.error_flash_cancelled,
    FlashErrorReason.internal => context.l10n?.error_generic,
  };

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is FlashError &&
          runtimeType == other.runtimeType &&
          reason == other.reason;

  @override
  int get hashCode => Object.hash(runtimeType, reason);

  @override
  String toString() => 'FlashError{reason: $reason}';
}
