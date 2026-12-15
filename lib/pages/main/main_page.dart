import 'package:auto_route/auto_route.dart';
import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/blocs/customization/customization_bloc.dart';
import 'package:fluoro/cubits/drive/drive_cubit.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/blocs/regional_settings/regional_settings_bloc.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/customization/get_customization.dart';
import 'package:fluoro/models/regional_settings/get_regional_settings.dart';
import 'package:fluoro/pages/main/widgets/image_drop_target.dart';
import 'package:fluoro/pages/main/widgets/step_flow.dart';

/// The shell of the step flow, one step on screen at a time: the Image step, the Customization
/// step (Windows installers only), the Drive step, then the Flash.
///
/// Each step is a child route, hosted here: "Next" pushes the next step and "Back" pops it. The
/// step indicator follows the route on screen, and the Image says whether there is a
/// Customization step. The blocs live above the router, so every step reads the same Image,
/// Customization and Drives. The Customization is remembered across launches by the
/// CustomizationBloc: it survives a change of Image and "Flash another", and is only handed to a
/// Flash of an Image that has a Customization step.
@RoutePage()
class MainPage extends StatelessWidget implements AutoRouteWrapper {
  const MainPage({super.key});

  @override
  Widget wrappedRoute(BuildContext context) => MultiBlocProvider(
    providers: [
      BlocProvider<ImageBloc>(
        create: (context) => ImageBloc(imageRepository: context.read()),
      ),
      BlocProvider<DriveCubit>(
        create: (context) =>
            DriveCubit(driveRepository: context.read())..watch(),
      ),
      BlocProvider<CustomizationBloc>(
        create: (context) =>
            CustomizationBloc(customizationRepository: context.read())
              ..get(const GetCustomization()),
      ),
      BlocProvider<RegionalSettingsBloc>(
        create: (context) =>
            RegionalSettingsBloc(regionalSettingsRepository: context.read())
              ..get(const GetRegionalSettings()),
      ),
      BlocProvider<FlashCubit>(
        create: (context) => FlashCubit(flashRepository: context.read()),
      ),
    ],
    child: this,
  );

  @override
  Widget build(BuildContext context) => ScaffoldPage(
    header: PageHeader(title: context.l10n?.app_name.let((it) => Text(it))),
    content: ImageDropTarget(
      onDropped: (path) => _get(context, path),
      child: AutoRouter(
        builder: (context, content) => Column(
          spacing: AppSpacing.lg,
          children: [
            BlocSelector<ImageBloc, ImageState, bool>(
              selector: (state) => state.image?.hasCustomization ?? false,
              builder: (context, showCustomization) => StepFlow(
                showCustomization: showCustomization,
                activeStep: switch (context.watchRouter.current.name) {
                  CustomizationRoute.name => FlowStep.customization,
                  DriveRoute.name => FlowStep.drive,
                  FlashRoute.name => FlowStep.flash,
                  _ => FlowStep.image,
                },
              ),
            ),
            Expanded(child: content),
          ],
        ),
      ),
    ),
  );

  void _get(BuildContext context, String path) {
    if (context.router.topRoute.name == ImageRoute.name) {
      context.imageBloc.get(path);
    }
  }
}
