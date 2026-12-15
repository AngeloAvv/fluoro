import 'package:fluoro/models/image/get_image.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/misc/mappers/image_mapper.dart';
import 'package:fluoro/repositories/repository.dart';
import 'package:fluoro/services/local/image/image_picker_service.dart';
import 'package:fluoro/services/local/image/image_service.dart';

abstract interface class ImageRepository {
  /// Lets the user pick an Image and inspects it; null when the dialog was dismissed.
  Future<Image?> pick();

  Future<Image> get(GetImage params);
}

class const ImageRepositoryImpl({
  required final ImageService _imageService,
  required final ImagePickerService _imagePickerService,
  required final ImageMapper _imageMapper,
  required super.logger,
}) extends Repository implements ImageRepository {
  @override
  Future<Image?> pick() => safeCode(() async {
    try {
      logger.info('[$ImageRepository] Picking an Image');
      final picked = await _imagePickerService.pick();
      if (picked == null) {
        logger.info('[$ImageRepository] No Image picked');

        return null;
      }

      final dto = await _imageService.inspect(_imageMapper.toInspectPicked(picked));
      final image = _imageMapper.from(dto);
      logger.info('[$ImageRepository] Picked ${image.name}');

      return image;
    } catch (error, stackTrace) {
      logger.error('[$ImageRepository] Error picking an Image', error, stackTrace);

      rethrow;
    }
  });

  @override
  Future<Image> get(GetImage params) => safeCode(() async {
    try {
      logger.info('[$ImageRepository] Getting ${params.path}');
      final dto = await _imageService.inspect(_imageMapper.toInspect(params));
      final image = _imageMapper.from(dto);
      logger.info('[$ImageRepository] Got ${image.name}');

      return image;
    } catch (error, stackTrace) {
      logger.error('[$ImageRepository] Error getting ${params.path}', error, stackTrace);

      rethrow;
    }
  });
}
