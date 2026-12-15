import 'package:fluoro/misc/mappers/drive_mapper.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/repositories/repository.dart';
import 'package:fluoro/services/local/drive/drive_service.dart';

abstract interface class DriveRepository {
  /// The connected Drives, again every time one is plugged in or removed.
  Stream<List<Drive>> watch();
}

class const DriveRepositoryImpl({
  required final DriveService _driveService,
  required final DriveMapper _driveMapper,
  required super.logger,
}) extends Repository implements DriveRepository {
  @override
  Stream<List<Drive>> watch() => _driveService
      .watch()
      .map(
        (drives) => drives.map(_driveMapper.from).toList(growable: false),
      )
      .safeCode();
}
