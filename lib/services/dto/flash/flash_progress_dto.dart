import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:pine/pine.dart';

part 'flash_progress_dto.freezed.dart';

/// A progress report of a Flash, as sent by the native core.
@freezed
abstract class FlashProgressDTO extends DTO with _$FlashProgressDTO {
  const FlashProgressDTO._();

  const factory FlashProgressDTO({
    /// A `FLUORO_FLASH_PHASE_*` value.
    required int phase,
    required int bytesDone,
    required int bytesTotal,
    required int elapsedMs,
  }) = _FlashProgressDTO;
}
