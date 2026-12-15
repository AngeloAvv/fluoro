import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/di/dependency_injector.dart';
import 'package:fluoro/features/localization/app_localizations.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/features/theme/models/dark/theme.dart';
import 'package:fluoro/features/theme/models/light/theme.dart';
import 'package:fluoro/features/theme/widgets/theme_selector.dart';

class App extends StatelessWidget {
  final _router = AppRouter();

  App({super.key});

  @override
  Widget build(BuildContext context) => DependencyInjector(
        child: ThemeSelector(
          builder: (context, mode) => FluentApp.router(
            onGenerateTitle: (context) => context.l10n?.app_name ?? 'app_name',
            debugShowCheckedModeBanner: false,
            routeInformationParser: _router.defaultRouteParser(),
            routerDelegate: _router.delegate(),
            theme: lightTheme,
            darkTheme: darkTheme,
            themeMode: mode,
            supportedLocales: AppLocalizations.supportedLocales,
            localizationsDelegates: AppLocalizations.localizationsDelegates,
          ),
        ),
      );
}
