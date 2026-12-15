import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// Why an Image could not be inspected.
enum ImageErrorReason { unreadable, notAnImage, internal }

class ImageError extends LocalizedError {
  final ImageErrorReason reason;

  ImageError(this.reason);

  @override
  String? localizedString(BuildContext context) => switch (reason) {
        ImageErrorReason.unreadable => context.l10n?.error_image_unreadable,
        ImageErrorReason.notAnImage => context.l10n?.error_image_not_an_image,
        ImageErrorReason.internal => context.l10n?.error_generic,
      };

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is ImageError && runtimeType == other.runtimeType && reason == other.reason;

  @override
  int get hashCode => Object.hash(runtimeType, reason);

  @override
  String toString() => 'ImageError{reason: $reason}';
}
