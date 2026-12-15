import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// Why the Drives could not be listed.
enum DriveErrorReason { unsupported, unavailable, internal }

class DriveError extends LocalizedError {
  final DriveErrorReason reason;

  DriveError(this.reason);

  @override
  String? localizedString(BuildContext context) => switch (reason) {
        DriveErrorReason.unsupported => context.l10n?.error_drives_unsupported,
        DriveErrorReason.unavailable => context.l10n?.error_drives_unavailable,
        DriveErrorReason.internal => context.l10n?.error_generic,
      };

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is DriveError && runtimeType == other.runtimeType && reason == other.reason;

  @override
  int get hashCode => Object.hash(runtimeType, reason);

  @override
  String toString() => 'DriveError{reason: $reason}';
}
