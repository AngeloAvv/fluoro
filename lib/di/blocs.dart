part of 'dependency_injector.dart';

final List<BlocProvider> _blocs = [
  BlocProvider<PreferencesBloc>(
    create: (context) => PreferencesBloc(
      preferencesRepository: context.read(),
    )..fetch(),
  ),
];
