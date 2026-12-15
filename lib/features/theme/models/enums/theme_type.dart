import 'package:flutter/widgets.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

enum ThemeType { system, light, dark }

extension ThemeExtensions on ThemeType {
  String? localize(BuildContext context) {
    switch (this) {
      case ThemeType.system:
        return context.l10n?.theme_system;
      case ThemeType.light:
        return context.l10n?.theme_light;
      case ThemeType.dark:
        return context.l10n?.theme_dark;
    }
  }
}
