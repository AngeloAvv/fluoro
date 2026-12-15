import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/flash/flash_phase.dart';
import 'package:fluoro/models/flash/flash_progress.dart';

void main() {
  group('FlashProgress', () {
    test('a phase without a total is indeterminate and has no speed', () {
      const progress = FlashProgress(phase: FlashPhase.preparing);

      expect(progress.isIndeterminate, isTrue);
      expect(progress.percent, 0);
      expect(progress.bytesPerSecond, isNull);
      expect(progress.remaining, isNull);
    });

    test('derives percentage, speed and time remaining from the bytes', () {
      const progress = FlashProgress(
        phase: FlashPhase.writing,
        bytesDone: 100 * 1024 * 1024,
        bytesTotal: 400 * 1024 * 1024,
        elapsed: Duration(seconds: 10),
      );

      expect(progress.isIndeterminate, isFalse);
      expect(progress.percent, 25);
      expect(progress.bytesPerSecond, 10 * 1024 * 1024);
      expect(progress.formattedSpeed, '10.0 MB');
      expect(progress.remaining, const Duration(seconds: 30));
    });

    test('splits a long time remaining into minutes and seconds', () {
      const progress = FlashProgress(
        phase: FlashPhase.writing,
        bytesDone: 1024 * 1024,
        bytesTotal: 200 * 1024 * 1024,
        elapsed: Duration(seconds: 1),
      );

      expect(progress.remainingMinutes, 3);
      expect(progress.remainingSeconds, 19);
    });

    test('has no speed before any byte is written or any time elapsed', () {
      const nothingWritten = FlashProgress(
        phase: FlashPhase.writing,
        bytesTotal: 100,
        elapsed: Duration(seconds: 1),
      );
      const noTime = FlashProgress(
        phase: FlashPhase.writing,
        bytesDone: 10,
        bytesTotal: 100,
      );

      expect(nothingWritten.bytesPerSecond, isNull);
      expect(noTime.bytesPerSecond, isNull);
    });
  });
}
