import 'package:auto_route/auto_route.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/pages/main/main_page.dart';

import 'test_app.dart';

/// The route of [MainPage] as the tests host it: the page itself, without the blocs its
/// `wrappedRoute` would build, which the tests provide as mocks above the app.
class MainTestRoute extends PageRouteInfo<void> {
  const MainTestRoute({List<PageRouteInfo>? children})
    : super(name, initialChildren: children);

  static const String name = 'MainTestRoute';

  static PageInfo page = PageInfo(
    name,
    builder: (data) => const _MainPageWithoutBlocs(),
  );
}

/// The step flow of the app, with [MainTestRoute] as its root.
class MainTestRouter extends RootStackRouter {
  @override
  RouteType get defaultRouteType => RouteType.custom(
    transitionsBuilder: TransitionsBuilders.noTransition,
  );

  @override
  final List<AutoRoute> routes = [
    AutoRoute(
      path: '/',
      page: MainTestRoute.page,
      children: [
        AutoRoute(page: ImageRoute.page, initial: true),
        AutoRoute(page: CustomizationRoute.page),
        AutoRoute(page: DriveRoute.page),
        AutoRoute(page: FlashRoute.page),
      ],
    ),
  ];
}

class _MainPageWithoutBlocs extends MainPage {
  const _MainPageWithoutBlocs();

  @override
  Widget wrappedRoute(BuildContext context) => this;
}

/// Starts the step flow on [steps] (the last one is on screen), with [providers] above it.
/// [settle] is false for a step with an animation that never ends.
Future<void> pumpSteps(
  WidgetTester tester, {
  required List<PageRouteInfo> steps,
  required List<BlocProvider<StateStreamableSource<Object?>>> providers,
  bool settle = true,
}) async {
  await tester.pumpWidget(
    MultiBlocProvider(
      providers: providers,
      child: TestApp(
        localizationsEnabled: true,
        router: MainTestRouter(),
        initialRoutes: [MainTestRoute(children: steps)],
      ),
    ),
  );
  if (settle) {
    await tester.pumpAndSettle();
  } else {
    for (var frame = 0; frame < 3; frame++) {
      await tester.pump(const Duration(milliseconds: 100));
    }
  }
}
