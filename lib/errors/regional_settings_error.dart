import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// Why the regional settings of the current Windows user could not be read.
enum RegionalSettingsErrorReason { unavailable, internal }

class RegionalSettingsError extends LocalizedError {
  final RegionalSettingsErrorReason reason;

  RegionalSettingsError(this.reason);

  @override
  String? localizedString(BuildContext context) => switch (reason) {
    RegionalSettingsErrorReason.unavailable =>
      context.l10n?.error_regional_settings_unavailable,
    RegionalSettingsErrorReason.internal => context.l10n?.error_generic,
  };

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is RegionalSettingsError &&
          runtimeType == other.runtimeType &&
          reason == other.reason;

  @override
  int get hashCode => Object.hash(runtimeType, reason);

  @override
  String toString() => 'RegionalSettingsError{reason: $reason}';
}
