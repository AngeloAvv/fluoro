import 'package:flutter_essentials_kit/extensions/commons.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:fluoro/misc/mappers/image_mapper.dart';
import 'package:fluoro/services/dto/image/picked_image_dto.dart';
import 'package:fluoro/services/service.dart';

/// The file dialog the user picks an Image with.
abstract interface class ImagePickerService {
  /// The chosen file, or null when the user dismissed the dialog.
  Future<PickedImageDTO?> pick();
}

class const ImagePickerServiceImpl({
  required final FileSelectorPlatform _fileSelector,
  required final ImageMapper _imageMapper,
  required super.logger,
}) extends Service implements ImagePickerService {
  static const _imageExtensions = ['iso', 'img', 'xz', 'gz', 'zst', 'bz2'];
  static const imageTypeGroup = XTypeGroup(label: 'Images', extensions: _imageExtensions);

  @override
  Future<PickedImageDTO?> pick() async {
    try {
      logger.info('[$ImagePickerService] Opening the file dialog');
      final file = await _fileSelector.openFile(
        acceptedTypeGroups: const [imageTypeGroup],
      );
      final dto = file?.let(_imageMapper.fromFile);
      logger.info('[$ImagePickerService] Picked ${dto?.path}');

      return dto;
    } catch (error, stackTrace) {
      logger.error('[$ImagePickerService] Error picking an Image', error, stackTrace);

      rethrow;
    }
  }
}
