part of 'image_bloc.dart';

@freezed
sealed class ImageState with _$ImageState {
  const factory ImageState.initial() = InitialImageState;

  const factory ImageState.picking() = PickingImageState;

  const factory ImageState.picked(Image image) = PickedImageState;

  const factory ImageState.nonePicked() = NonePickedImageState;

  const factory ImageState.errorPicking(LocalizedError error) =
      ErrorPickingImageState;

  const factory ImageState.getting() = GettingImageState;

  const factory ImageState.got(Image image) = GotImageState;

  const factory ImageState.errorGetting(LocalizedError error) =
      ErrorGettingImageState;
}

extension ImageStateImage on ImageState {
  /// The Image the state holds, if one is chosen.
  Image? get image => switch (this) {
    PickedImageState(:final image) || GotImageState(:final image) => image,
    _ => null,
  };
}
