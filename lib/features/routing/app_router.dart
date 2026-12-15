import 'package:auto_route/auto_route.dart';
import 'package:fluoro/pages/main/main_page.dart';
import 'package:fluoro/pages/main/steps/customization_page.dart';
import 'package:fluoro/pages/main/steps/drive_page.dart';
import 'package:fluoro/pages/main/steps/flash_page.dart';
import 'package:fluoro/pages/main/steps/image_page.dart';
import 'package:fluoro/pages/settings/settings_page.dart';

part 'app_router.gr.dart';

@AutoRouterConfig()
class AppRouter extends RootStackRouter {
  @override
  RouteType get defaultRouteType => RouteType.custom(
        transitionsBuilder: TransitionsBuilders.fadeIn,
      );

  @override
  final List<AutoRoute> routes = [
    AutoRoute(
      path: '/',
      page: MainRoute.page,
      children: [
        AutoRoute(page: ImageRoute.page, initial: true),
        AutoRoute(page: CustomizationRoute.page),
        AutoRoute(page: DriveRoute.page),
        AutoRoute(page: FlashRoute.page),
      ],
    ),
    AutoRoute(page: SettingsRoute.page),
  ];
}
