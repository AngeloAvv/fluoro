import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/features/theme/extensions/theme_localizations.dart';
import 'package:fluoro/pages/settings/semantics/settings_semantics.dart';

class ThemeTile extends StatelessWidget {
  final ThemeMode theme;
  final ValueChanged<ThemeMode?>? onChanged;

  const ThemeTile(this.theme, {super.key, this.onChanged});

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: themeTile,
        child: ListTile(
          leading: const Icon(FluentIcons.lightbulb),
          title: Text(context.l10n?.settings_theme ?? 'settings_theme'),
          trailing: ComboBox<ThemeMode>(
            value: theme,
            items: ThemeMode.values
                .map(
                  (mode) => ComboBoxItem<ThemeMode>(
                    value: mode,
                    child: Text(
                      mode.localizedString(context) ?? mode.name,
                    ),
                  ),
                )
                .toList(growable: false),
            onChanged: onChanged,
          ),
        ),
      );
}
