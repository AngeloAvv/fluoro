import 'package:auto_route/auto_route.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/flash/delete_flash.dart';
import 'package:fluoro/pages/main/widgets/dialogs/stop_flash_dialog.dart';
import 'package:fluoro/pages/main/widgets/flash_cancelled_view.dart';
import 'package:fluoro/pages/main/widgets/flash_error_view.dart';
import 'package:fluoro/pages/main/widgets/flash_progress_view.dart';
import 'package:fluoro/pages/main/widgets/flash_success_view.dart';

/// The Flash step: the Flash of the Image onto the Drive, from its start to the ejected Drive,
/// or to the failure or the cancellation that ends it.
@RoutePage()
class FlashPage extends StatelessWidget {
  const FlashPage({super.key});

  @override
  Widget build(BuildContext context) => BlocBuilder<FlashCubit, FlashState>(
    builder: (context, state) => switch (state) {
      CreatingFlashState(:final drive) ||
      ErrorDeletingFlashState(:final drive) => FlashProgressView(
        onStop: () => _confirmStop(context, drive),
      ),
      ProgressedFlashState(:final drive, :final progress) => FlashProgressView(
        progress: progress,
        onStop: () => _confirmStop(context, drive),
      ),
      DeletingFlashState() => const FlashProgressView(stopping: true),
      DeletedFlashState() => FlashCancelledView(
        onBack: () => _backToDrive(context),
      ),
      CreatedFlashState() => FlashSuccessView(
        onFlashAnother: () => _flashAnother(context),
      ),
      ErrorCreatingFlashState(:final error) => FlashErrorView(
        error: error,
        onBack: () => _backToDrive(context),
      ),
      InitialFlashState() => const SizedBox.shrink(),
    },
  );

  Future<void> _confirmStop(BuildContext context, Drive drive) {
    final cubit = context.flashCubit;

    return showDialog<void>(
      context: context,
      builder: (_) => StopFlashDialog(
        onConfirmed: () => cubit.delete(DeleteFlash(drive: drive)),
      ),
    );
  }

  void _backToDrive(BuildContext context) {
    final cubit = context.flashCubit;
    final router = context.router;

    router.pop();
    cubit.reset();
  }

  void _flashAnother(BuildContext context) {
    final cubit = context.flashCubit;
    final router = context.router;

    router.replaceAll([const ImageRoute()]);
    cubit.reset();
  }
}
