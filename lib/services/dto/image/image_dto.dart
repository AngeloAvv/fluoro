import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';

part 'image_dto.freezed.dart';

/// An Image as reported by the native core. `kind` carries the wire value of `FLUORO_IMAGE_KIND_*`.
@freezed
abstract class ImageDTO extends DTO with _$ImageDTO {
  const ImageDTO._();

  const factory ImageDTO({
    required String path,
    required int kind,
    required int sizeBytes,
    String? volumeLabel,
    String? installImagePath,
    required int installImageSizeBytes,
    required int compression,
    required bool sizeIsExact,
  }) = _ImageDTO;
}
