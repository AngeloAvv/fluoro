import 'package:auto_route/auto_route.dart';
import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/widgets/image_empty_view.dart';
import 'package:fluoro/pages/main/widgets/image_error_view.dart';
import 'package:fluoro/pages/main/widgets/image_picked_view.dart';
import 'package:fluoro/widgets/loading_widget.dart';

/// The Image step: the Image the user is about to flash. A chosen Image moves the flow on.
@RoutePage()
class ImagePage extends StatelessWidget {
  const ImagePage({super.key});

  @override
  Widget build(BuildContext context) => BlocListener<ImageBloc, ImageState>(
    listenWhen: (_, state) =>
        state is PickedImageState || state is GotImageState,
    listener: (context, state) => switch (state) {
      PickedImageState(:final image) ||
      GotImageState(:final image) => _onChosen(context, image),
      _ => null,
    },
    child: BlocBuilder<ImageBloc, ImageState>(
      buildWhen: (_, state) => switch (state) {
        PickingImageState() => false,
        NonePickedImageState() => false,
        _ => true,
      },
      builder: (context, state) => switch (state) {
        GettingImageState() => const LoadingWidget(),
        PickedImageState(:final image) ||
        GotImageState(:final image) => ImagePickedView(
          image: image,
          onChangeImage: () => context.imageBloc.pick(),
          onNext: () => _next(context, image),
        ),
        ErrorPickingImageState(:final error) ||
        ErrorGettingImageState(:final error) => ImageErrorView(
          error: error,
          onSelect: () => context.imageBloc.pick(),
        ),
        _ => ImageEmptyView(onSelect: () => context.imageBloc.pick()),
      },
    ),
  );

  void _onChosen(BuildContext context, Image image) {
    if (context.router.current.name == ImageRoute.name) {
      _next(context, image);
    }
  }

  void _next(BuildContext context, Image image) => context.router.push(
    image.hasCustomization ? const CustomizationRoute() : const DriveRoute(),
  );
}
