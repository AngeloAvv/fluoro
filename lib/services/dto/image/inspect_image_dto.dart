import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';

part 'inspect_image_dto.freezed.dart';

/// Operation DTO: inspect the Image stored at [path].
@freezed
abstract class InspectImageDTO extends DTO with _$InspectImageDTO {
  const InspectImageDTO._();

  const factory InspectImageDTO({required String path}) = _InspectImageDTO;
}
