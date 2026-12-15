import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';

part 'delete_flash_dto.freezed.dart';

/// Which running Flash the native core is asked to stop: the one onto this Drive.
@freezed
abstract class DeleteFlashDTO extends DTO with _$DeleteFlashDTO {
  const DeleteFlashDTO._();

  const factory DeleteFlashDTO({required String driveId}) = _DeleteFlashDTO;
}
