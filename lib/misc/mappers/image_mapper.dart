import 'package:cross_file/cross_file.dart';
import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/models/image/get_image.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/misc/mappers/image_compression_mapper.dart';
import 'package:fluoro/misc/mappers/image_kind_mapper.dart';
import 'package:fluoro/services/dto/image/image_dto.dart';
import 'package:fluoro/services/dto/image/inspect_image_dto.dart';
import 'package:fluoro/services/dto/image/picked_image_dto.dart';
import 'package:fluoro/services/local/ffi/native_image_info.dart';

part 'image_mapper.g.dart';

@Mapper(uses: {ImageKindMapper, ImageCompressionMapper})
abstract class ImageMapper {
  const ImageMapper();

  ImageDTO fromNative(NativeImageInfo info);

  Image from(ImageDTO dto);

  PickedImageDTO fromFile(XFile file);

  InspectImageDTO toInspect(GetImage params);

  InspectImageDTO toInspectPicked(PickedImageDTO picked);
}
