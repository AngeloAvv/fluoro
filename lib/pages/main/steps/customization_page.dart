import 'package:auto_route/auto_route.dart';
import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/blocs/customization/customization_bloc.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/blocs/regional_settings/regional_settings_bloc.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/customization/edit_customization.dart';
import 'package:fluoro/pages/main/widgets/customization_view.dart';
import 'package:fluoro/pages/main/widgets/image_empty_view.dart';

/// The Customization step, only for an Image that has one: what the user changes in Windows
/// Setup, remembered across launches by the CustomizationBloc.
@RoutePage()
class CustomizationPage extends StatelessWidget {
  const CustomizationPage({super.key});

  @override
  Widget build(BuildContext context) =>
      switch (context.watchImageBloc.state.image) {
        final image? => CustomizationView(
          image: image,
          customization: context.watchCustomizationBloc.state.customization,
          regionalSettings: context.watchRegionalSettingsBloc.state.settings,
          onCustomizationChanged: (customization) =>
              _setCustomization(context, customization),
          onBack: () => context.router.pop(),
          onNext: () => context.router.push(const DriveRoute()),
        ),
        null => ImageEmptyView(
          onSelect: () => context.router.replaceAll([const ImageRoute()]),
        ),
      };

  void _setCustomization(BuildContext context, Customization customization) =>
      context.customizationBloc.edit(
        EditCustomization(customization: customization),
      );
}
