import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';

part 'picked_image_dto.freezed.dart';

/// The file the user chose in the file dialog.
@freezed
abstract class PickedImageDTO extends DTO with _$PickedImageDTO {
  const PickedImageDTO._();

  const factory PickedImageDTO({required String path}) = _PickedImageDTO;
}
