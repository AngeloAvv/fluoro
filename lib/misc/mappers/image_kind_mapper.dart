import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/models/image/image_kind.dart';

part 'image_kind_mapper.g.dart';

/// Converts the native `FLUORO_IMAGE_KIND_*` wire values (see `fluoro.h`) into [ImageKind].
@Mapper()
abstract class ImageKindMapper {
  const ImageKindMapper();

  @ValueMapping(source: '2', target: 'windowsInstaller')
  @ValueMapping(source: '1', target: 'hybridLinux')
  @ValueMapping(source: ValueMapping.anyRemaining, target: 'unknown')
  ImageKind fromRaw(int? raw);
}
