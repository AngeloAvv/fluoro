import 'dart:async';

import 'package:rxdart/rxdart.dart';
import 'package:fluoro/misc/mappers/flash_mapper.dart';
import 'package:fluoro/services/dto/flash/create_flash_dto.dart';
import 'package:fluoro/services/dto/flash/delete_flash_dto.dart';
import 'package:fluoro/services/dto/flash/flash_progress_dto.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/service.dart';

/// Flashes an Image onto a Drive, delegated to the native core.
abstract interface class FlashService {
  /// Starts the Flash and reports every phase change and progress. The stream closes when
  /// the Flash succeeded and ends with a `FlashError` when it failed. Cancelling the
  /// subscription stops the Flash.
  Stream<FlashProgressDTO> create(CreateFlashDTO params);

  /// Asks the Flash onto the Drive to stop. The stream of that Flash then ends with a
  /// `FlashError` whose reason is `cancelled`; the Drive is left as it is.
  Future<void> delete(DeleteFlashDTO params);
}

class const FlashServiceImpl({
  required final FluoroLibrary _fluoroLibrary,
  required final FlashMapper _flashMapper,
  required super.logger,
}) extends Service implements FlashService {
  @override
  Stream<FlashProgressDTO> create(CreateFlashDTO params) {
    logger.info(
      '[$FlashService] Flashing ${params.imagePath} onto ${params.driveId}',
    );

    return _fluoroLibrary
        .flash(_flashMapper.toNativeRequest(params))
        .map(_flashMapper.fromNative)
        .doOnData(
          (progress) => logger.debug(
            '[$FlashService] Phase ${progress.phase}: ${progress.bytesDone}/${progress.bytesTotal}',
          ),
        )
        .doOnError(
          (error, stackTrace) =>
              logger.error('[$FlashService] Error flashing', error, stackTrace),
        )
        .doOnDone(() => logger.info('[$FlashService] Flash ended'));
  }

  @override
  Future<void> delete(DeleteFlashDTO params) async {
    try {
      logger.info(
        '[$FlashService] Cancelling the Flash onto ${params.driveId}',
      );

      await _fluoroLibrary.cancelFlash(params.driveId);

      logger.info(
        '[$FlashService] Asked the Flash onto ${params.driveId} to stop',
      );
    } catch (error, stackTrace) {
      logger.error(
        '[$FlashService] Error cancelling the Flash onto ${params.driveId}',
        error,
        stackTrace,
      );

      rethrow;
    }
  }
}
