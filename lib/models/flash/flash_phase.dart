import 'package:flutter/widgets.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// What a Flash is doing. A `Raw` Flash goes through preparing, writing, verifying (when
/// asked) and finishing; an `Extract` Flash through preparing, partitioning, formatting,
/// copying, splitting (only when the Windows install image is too big for FAT32) and
/// finishing; with a Customization, customizing comes right after preparing, and an oversized
/// `install.esd` adds converting (still before the Drive is touched). Later phases are added
/// here.
enum FlashPhase {
  preparing,
  writing,
  verifying,
  finishing,
  partitioning,
  formatting,
  copying,
  splitting,
  customizing,
  converting,
}

extension FlashPhaseLocalizations on FlashPhase {
  String localizedString(BuildContext context) => switch (this) {
    FlashPhase.preparing =>
      context.l10n?.flash_phase_preparing ?? 'flash_phase_preparing',
    FlashPhase.writing =>
      context.l10n?.flash_phase_writing ?? 'flash_phase_writing',
    FlashPhase.verifying =>
      context.l10n?.flash_phase_verifying ?? 'flash_phase_verifying',
    FlashPhase.finishing =>
      context.l10n?.flash_phase_finishing ?? 'flash_phase_finishing',
    FlashPhase.partitioning =>
      context.l10n?.flash_phase_partitioning ?? 'flash_phase_partitioning',
    FlashPhase.formatting =>
      context.l10n?.flash_phase_formatting ?? 'flash_phase_formatting',
    FlashPhase.copying =>
      context.l10n?.flash_phase_copying ?? 'flash_phase_copying',
    FlashPhase.splitting =>
      context.l10n?.flash_phase_splitting ?? 'flash_phase_splitting',
    FlashPhase.customizing =>
      context.l10n?.flash_phase_customizing ?? 'flash_phase_customizing',
    FlashPhase.converting =>
      context.l10n?.flash_phase_converting ?? 'flash_phase_converting',
  };
}
