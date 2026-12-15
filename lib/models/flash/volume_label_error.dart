import 'package:flutter/widgets.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// Why a text is not a FAT32 volume label.
enum VolumeLabelError { empty, tooLong, forbiddenCharacter }

extension VolumeLabelErrorLocalizations on VolumeLabelError {
  String localizedString(BuildContext context) => switch (this) {
    VolumeLabelError.empty =>
      context.l10n?.flash_volume_label_empty ?? 'flash_volume_label_empty',
    VolumeLabelError.tooLong =>
      context.l10n?.flash_volume_label_too_long ??
          'flash_volume_label_too_long',
    VolumeLabelError.forbiddenCharacter =>
      context.l10n?.flash_volume_label_forbidden_character ??
          'flash_volume_label_forbidden_character',
  };
}
