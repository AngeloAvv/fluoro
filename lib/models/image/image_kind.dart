import 'package:flutter/widgets.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// What Fluoro recognizes an Image to be.
enum ImageKind { windowsInstaller, hybridLinux, unknown }

extension ImageKindLocalizations on ImageKind {
  String? localizedString(BuildContext context) => switch (this) {
        ImageKind.windowsInstaller =>
          context.l10n?.image_kind_windows_installer,
        ImageKind.hybridLinux => context.l10n?.image_kind_hybrid_linux,
        ImageKind.unknown => context.l10n?.image_kind_unknown,
      };
}
