import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluent_ui/fluent_ui.dart';

extension ThemeLocalizations on ThemeMode {
  String? localizedString(BuildContext context) {
    switch (this) {
      case ThemeMode.light:
        return context.l10n?.theme_light;
      case ThemeMode.dark:
        return context.l10n?.theme_dark;
      case ThemeMode.system:
        return context.l10n?.theme_system;
    }
  }
}
