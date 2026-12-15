import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/services/dto/drive/drive_dto.dart';
import 'package:fluoro/services/local/ffi/native_drive.dart';

part 'drive_mapper.g.dart';

@Mapper()
abstract class DriveMapper {
  const DriveMapper();

  DriveDTO fromNative(NativeDrive drive);

  Drive from(DriveDTO dto);
}
