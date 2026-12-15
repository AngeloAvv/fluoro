import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';

part 'drive_dto.freezed.dart';

/// A Drive as reported by the native core.
@freezed
abstract class DriveDTO extends DTO with _$DriveDTO {
  const DriveDTO._();

  const factory DriveDTO({
    required String id,
    required String name,
    required int sizeBytes,
    required String devicePath,
    required bool removable,
    required bool usb,
    required bool system,
  }) = _DriveDTO;
}
