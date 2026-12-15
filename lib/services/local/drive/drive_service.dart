import 'dart:async';

import 'package:fluoro/misc/mappers/drive_mapper.dart';
import 'package:fluoro/services/dto/drive/drive_dto.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/service.dart';

/// The Drives connected to the computer, listed by the native core.
abstract interface class DriveService {
  /// The Drives right now, then again every time one is plugged in or removed. Cancelling
  /// the subscription stops the native notification.
  Stream<List<DriveDTO>> watch();
}

class const DriveServiceImpl({
  required final FluoroLibrary _fluoroLibrary,
  required final DriveMapper _driveMapper,
  required super.logger,
}) extends Service implements DriveService {
  @override
  Stream<List<DriveDTO>> watch() {
    StreamSubscription<void>? changes;
    var queue = Future<void>.value();
    late final StreamController<List<DriveDTO>> controller;

    void refresh() {
      queue = queue.then((_) async {
        if (controller.isClosed) {
          return;
        }
        try {
          controller.add(await _list());
        } catch (error, stackTrace) {
          logger.error('[$DriveService] Error listing the Drives', error, stackTrace);
          controller.addError(error, stackTrace);
        }
      });
    }

    controller = StreamController<List<DriveDTO>>(
      onListen: () {
        logger.info('[$DriveService] Watching the Drives');
        changes = _fluoroLibrary.watchDrives().listen(
          (_) => refresh(),
          onError: (Object error, StackTrace stackTrace) {
            logger.error('[$DriveService] Error watching the Drives', error, stackTrace);
            controller.addError(error, stackTrace);
          },
        );
        refresh();
      },
      onCancel: () async {
        await changes?.cancel();
        await controller.close();
      },
    );

    return controller.stream;
  }

  Future<List<DriveDTO>> _list() async {
    final drives = (await _fluoroLibrary.listDrives())
        .map(_driveMapper.fromNative)
        .toList(growable: false);
    logger.info('[$DriveService] Listed ${drives.length} Drives');

    return drives;
  }
}
