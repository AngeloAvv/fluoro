import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/flash_mapper.dart';
import 'package:fluoro/models/flash/create_flash.dart';
import 'package:fluoro/models/flash/delete_flash.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/repositories/repository.dart';
import 'package:fluoro/services/local/flash/flash_service.dart';
import 'package:rxdart/rxdart.dart';

abstract interface class FlashRepository {
  /// Flashes the Image onto the Drive, reporting every phase change and progress. The
  /// stream closes once the Drive is flashed and ejected, and ends with an error when the
  /// Flash fails.
  Stream<FlashProgress> create(CreateFlash params);

  /// Cancels the running Flash. The stream of that Flash then ends with a `FlashError`
  /// whose reason is `cancelled`; the Drive is left as it is.
  Future<void> delete(DeleteFlash params);
}

class const FlashRepositoryImpl({
  required final FlashService _flashService,
  required final FlashMapper _flashMapper,
  required super.logger,
}) extends Repository implements FlashRepository {
  @override
  Stream<FlashProgress> create(CreateFlash params) {
    try {
      logger.info(
        '[$FlashRepository] Flashing ${params.image.name} onto ${params.drive.name}',
      );

      return _flashService
          .create(_flashMapper.toCreate(params))
          .map(_flashMapper.from)
          .doOnData(
            (progress) => logger.debug(
              '[$FlashRepository] ${progress.phase}: ${progress.percent}%',
            ),
          )
          .doOnDone(
            () =>
                logger.info('[$FlashRepository] Flashed ${params.image.name}'),
          )
          .safeCode();
    } catch (error, stackTrace) {
      logger.error(
        '[$FlashRepository] Error flashing ${params.image.name}',
        error,
        stackTrace,
      );

      return Stream.error(RepositoryError(error));
    }
  }

  @override
  Future<void> delete(DeleteFlash params) => safeCode(() async {
    logger.info('[$FlashRepository] Cancelling the Flash onto ${params.drive.name}');

    await _flashService.delete(_flashMapper.toDelete(params));

    logger.info('[$FlashRepository] Asked the Flash onto ${params.drive.name} to stop');
  });
}
