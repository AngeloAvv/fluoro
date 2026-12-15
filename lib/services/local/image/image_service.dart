import 'package:fluoro/misc/mappers/image_mapper.dart';
import 'package:fluoro/services/dto/image/image_dto.dart';
import 'package:fluoro/services/dto/image/inspect_image_dto.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/service.dart';

/// Image inspection, delegated to the native core.
abstract interface class ImageService {
  Future<ImageDTO> inspect(InspectImageDTO params);
}

class const ImageServiceImpl({
  required final FluoroLibrary _fluoroLibrary,
  required final ImageMapper _imageMapper,
  required super.logger,
}) extends Service implements ImageService {
  @override
  Future<ImageDTO> inspect(InspectImageDTO params) async {
    try {
      logger.info('[$ImageService] Inspecting ${params.path}');
      final info = await _fluoroLibrary.inspectImage(params.path);
      final dto = _imageMapper.fromNative(info);
      logger.info('[$ImageService] Inspected ${params.path}: kind ${dto.kind}');

      return dto;
    } catch (error, stackTrace) {
      logger.error('[$ImageService] Error inspecting ${params.path}', error, stackTrace);

      rethrow;
    }
  }
}
