import 'package:auto_route/auto_route.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/app_localizations.dart';

typedef OnLoadContext = void Function(BuildContext context);

class TestApp extends StatelessWidget {
  final OnLoadContext? onLoadContext;
  final Widget? home;
  final bool localizationsEnabled;
  final bool excludeSemantics;
  final RootStackRouter? router;

  /// The routes the router starts on, instead of its initial ones.
  final List<PageRouteInfo>? initialRoutes;
  final FluentThemeData? theme;

  const TestApp({
    super.key,
    this.onLoadContext,
    this.home,
    this.localizationsEnabled = false,
    this.excludeSemantics = false,
    this.theme,
    this.router,
    this.initialRoutes,
  });

  @override
  Widget build(BuildContext context) {
    final app = router != null
        ? FluentApp.router(
            routeInformationParser: router!.defaultRouteParser(),
            routerDelegate: router!.delegate(
              deepLinkBuilder:
                  initialRoutes?.let((routes) => (_) => DeepLink(routes)),
            ),
            localizationsDelegates: _localizationsDelegate,
            builder: _builder,
            theme: theme,
          )
        : FluentApp(
            home: home,
            builder: _builder,
            theme: theme,
            localizationsDelegates: _localizationsDelegate,
          );

    return excludeSemantics ? ExcludeSemantics(child: app) : app;
  }

  Iterable<LocalizationsDelegate<dynamic>>? get _localizationsDelegate =>
      localizationsEnabled
          ? [
              ...AppLocalizations.localizationsDelegates,
            ]
          : null;

  TransitionBuilder get _builder => (context, child) {
        onLoadContext?.call(context);

        return child ?? Container();
      };
}
