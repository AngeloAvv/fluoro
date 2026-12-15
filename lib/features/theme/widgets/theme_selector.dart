import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';

typedef ThemeSelectorWidgetBuilder = Widget Function(
  BuildContext context,
  ThemeMode mode,
);

class ThemeSelector extends StatelessWidget {
  final ThemeSelectorWidgetBuilder builder;

  const ThemeSelector({required this.builder, super.key});

  @override
  Widget build(BuildContext context) =>
      BlocBuilder<PreferencesBloc, PreferencesState>(
        buildWhen: (_, state) => switch (state) {
          FetchedPreferencesState() => true,
          _ => false,
        },
        builder: (context, state) => switch (state) {
          FetchedPreferencesState(:final theme) => builder(context, theme),
          _ => const SizedBox.shrink(),
        },
      );
}
