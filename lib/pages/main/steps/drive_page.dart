import 'package:auto_route/auto_route.dart';
import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:fluoro/blocs/customization/customization_bloc.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluoro/blocs/regional_settings/regional_settings_bloc.dart';
import 'package:fluoro/cubits/drive/drive_cubit.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/flash/create_flash.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/widgets/dialogs/flash_confirmation_dialog.dart';
import 'package:fluoro/pages/main/widgets/drive_column.dart';
import 'package:fluoro/pages/main/widgets/drive_error_view.dart';
import 'package:fluoro/pages/main/widgets/image_empty_view.dart';
import 'package:fluoro/pages/main/widgets/image_recap_column.dart';
import 'package:fluoro/widgets/loading_widget.dart';

/// The Drive step: the Drive the Image is flashed onto. A confirmed Flash starts here and moves
/// the flow on to the Flash step.
@RoutePage()
class DrivePage extends StatelessWidget {
  const DrivePage({super.key});

  @override
  Widget build(BuildContext context) => BlocListener<FlashCubit, FlashState>(
    listenWhen: (_, state) => state is CreatingFlashState,
    listener: (context, state) => switch (state) {
      CreatingFlashState() => context.router.push(const FlashRoute()),
      _ => null,
    },
    child: switch (context.watchImageBloc.state.image) {
      final image? => Row(
        spacing: AppSpacing.lg,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Expanded(
            flex: AppSpacing.imageColumnFlex,
            child: ImageRecapColumn(
              image: image,
              customization:
                  context.watchCustomizationBloc.state.customization,
              regionalSettingsOffered:
                  context.watchRegionalSettingsBloc.state.settings != null,
              onBack: () => context.router.pop(),
            ),
          ),
          Expanded(
            flex: AppSpacing.driveColumnFlex,
            child: switch (context.watchDriveCubit.state) {
              ErrorWatchingDriveState(:final error) => DriveErrorView(
                error: error,
                onRetry: () => context.driveCubit.watch(),
              ),
              final driveState &&
                  (WatchedDriveState() || EmptyDriveState()) =>
                DriveColumn(
                  key: ValueKey(image.path),
                  image: image,
                  drives: driveState.drives,
                  customizationValid: context
                      .watchCustomizationBloc
                      .state
                      .customization
                      .isValid,
                  verify: context.watchPreferencesBloc.state.verifyAfterFlash,
                  onVerifyChanged: (value) =>
                      context.preferencesBloc.setVerifyAfterFlash(value),
                  onFlash: (selection) =>
                      _confirmFlash(context, image, selection),
                ),
              _ => const LoadingWidget(),
            },
          ),
        ],
      ),
      null => ImageEmptyView(
        onSelect: () => context.router.replaceAll([const ImageRoute()]),
      ),
    },
  );

  Future<void> _confirmFlash(
    BuildContext context,
    Image image,
    DriveSelection selection,
  ) {
    final cubit = context.flashCubit;
    final customization = context.customizationBloc.state.customization;
    final regionalSettings = context.regionalSettingsBloc.state.settings;
    final verify = context.preferencesBloc.state.verifyAfterFlash;

    return showDialog<void>(
      context: context,
      builder: (_) => FlashConfirmationDialog(
        image: image,
        drive: selection.drive,
        onConfirmed: () => cubit.create(
          CreateFlash(
            image: image,
            drive: selection.drive,
            verify: image.isRaw && verify,
            customization: image.hasCustomization
                ? customization
                : customization.stock,
            regionalSettings:
                image.hasCustomization && customization.applyRegionalSettings
                ? regionalSettings
                : null,
            partitionScheme: selection.partitionScheme,
            volumeLabel: selection.volumeLabel,
          ),
        ),
      ),
    );
  }
}
