part of 'image_bloc.dart';

@freezed
sealed class ImageEvent with _$ImageEvent {
  const factory ImageEvent.pick() = PickImageEvent;

  const factory ImageEvent.get(String path) = GetImageEvent;
}
