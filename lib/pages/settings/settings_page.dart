import 'package:auto_route/auto_route.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/settings/widgets/theme_tile.dart';
import 'package:fluoro/widgets/loading_widget.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';

@RoutePage()
class SettingsPage extends StatelessWidget {
  const SettingsPage({super.key});

  @override
  Widget build(BuildContext context) => ScaffoldPage(
        header: PageHeader(
          title: Text(context.l10n?.title_settings ?? 'title_settings'),
        ),
        content: BlocBuilder<PreferencesBloc, PreferencesState>(
          buildWhen: (_, state) => switch (state) {
            FetchingPreferencesState() => true,
            FetchedPreferencesState() => true,
            ErrorFetchingPreferencesState() => true,
            _ => false,
          },
          builder: (context, state) => switch (state) {
            FetchingPreferencesState() => const LoadingWidget(),
            FetchedPreferencesState(:final theme) => ListView(
                padding: const EdgeInsets.symmetric(horizontal: AppSpacing.lg),
                children: [
                  Text(
                    context.l10n?.settings_app ?? 'settings_app',
                    style: context.theme.typography.subtitle,
                  ),
                  ThemeTile(
                    theme,
                    onChanged: (theme) => _setTheme(context, theme),
                  ),
                ],
              ),
            _ => const SizedBox.shrink(),
          },
        ),
      );

  void _setTheme(BuildContext context, ThemeMode? theme) {
    if (theme != null) {
      context.preferencesBloc.setTheme(theme);
    }
  }
}
