import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/models/image/image_compression.dart';

part 'image_compression_mapper.g.dart';

/// Converts the native `FLUORO_COMPRESSION_*` wire values (see `fluoro.h`) into [ImageCompression].
@Mapper()
abstract class ImageCompressionMapper {
  const ImageCompressionMapper();

  @ValueMapping(source: '4', target: 'bzip2')
  @ValueMapping(source: '3', target: 'zstd')
  @ValueMapping(source: '2', target: 'gzip')
  @ValueMapping(source: '1', target: 'xz')
  @ValueMapping(source: ValueMapping.anyRemaining, target: 'none')
  ImageCompression fromRaw(int? raw);
}
