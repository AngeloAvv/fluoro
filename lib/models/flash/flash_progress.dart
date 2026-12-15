import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/misc/byte_size.dart';
import 'package:fluoro/models/flash/flash_phase.dart';

part 'flash_progress.freezed.dart';

/// How far a Flash is, as reported by the native core.
@freezed
abstract class FlashProgress with _$FlashProgress {
  const FlashProgress._();

  const factory FlashProgress({
    required FlashPhase phase,

    /// Zero when the phase has no measurable length (the total is then zero too).
    @Default(0) int bytesDone,
    @Default(0) int bytesTotal,

    /// Time since the phase started.
    @Default(Duration.zero) Duration elapsed,
  }) = _FlashProgress;

  /// The phase has no measurable length: show a busy indicator, not a percentage.
  bool get isIndeterminate => bytesTotal == 0;

  /// Between 0 and 100.
  int get percent =>
      isIndeterminate ? 0 : (bytesDone * 100 ~/ bytesTotal).clamp(0, 100);

  /// Average speed since the phase started; null until it can be measured.
  int? get bytesPerSecond {
    final milliseconds = elapsed.inMilliseconds;

    return isIndeterminate || milliseconds <= 0 || bytesDone <= 0
        ? null
        : bytesDone * 1000 ~/ milliseconds;
  }

  /// `12.3 MB`, the speed in a binary unit; the `/s` is added by the localized string.
  String? get formattedSpeed => bytesPerSecond?.formattedBytes;

  /// Time left at the average speed; null until the speed can be measured.
  Duration? get remaining => bytesPerSecond?.let(
    (speed) => Duration(seconds: (bytesTotal - bytesDone) ~/ speed),
  );

  int? get remainingMinutes => remaining?.inMinutes;

  int? get remainingSeconds => remaining?.inSeconds.remainder(60);
}
