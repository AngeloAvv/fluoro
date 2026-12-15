import 'dart:async';

import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/models/image/get_image.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/repositories/image_repository.dart';

part 'image_bloc.freezed.dart';
part 'image_event.dart';
part 'image_state.dart';

/// The ImageBloc: the Image the user is about to flash.
class ImageBloc({
  required final ImageRepository _imageRepository,
}) extends Bloc<ImageEvent, ImageState> {
  this : super(const ImageState.initial()) {
    on<PickImageEvent>(_onPick);
    on<GetImageEvent>(_onGet);
  }

  /// Method used to add the [PickImageEvent] event
  void pick() => add(const ImageEvent.pick());

  /// Method used to add the [GetImageEvent] event
  void get(String path) => add(ImageEvent.get(path));

  FutureOr<void> _onPick(
    PickImageEvent event,
    Emitter<ImageState> emit,
  ) async {
    emit(const ImageState.picking());

    try {
      final image = await _imageRepository.pick();

      emit(image == null ? const ImageState.nonePicked() : ImageState.picked(image));
    } on LocalizedError catch (error) {
      emit(ImageState.errorPicking(error));
    } catch (_) {
      emit(ImageState.errorPicking(GenericError()));
    }
  }

  FutureOr<void> _onGet(
    GetImageEvent event,
    Emitter<ImageState> emit,
  ) async {
    emit(const ImageState.getting());

    try {
      final image = await _imageRepository.get(GetImage(path: event.path));

      emit(ImageState.got(image));
    } on LocalizedError catch (error) {
      emit(ImageState.errorGetting(error));
    } catch (_) {
      emit(ImageState.errorGetting(GenericError()));
    }
  }
}

extension ImageBlocExtension on BuildContext {
  /// Extension method used to get the [ImageBloc] instance
  ImageBloc get imageBloc => read<ImageBloc>();

  /// Extension method used to watch the [ImageBloc] instance: the widget rebuilds on every state.
  ImageBloc get watchImageBloc => watch<ImageBloc>();
}
