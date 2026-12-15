import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/flash/volume_label.dart';
import 'package:fluoro/models/flash/volume_label_error.dart';

void main() {
  group('VolumeLabel', () {
    group('fromImageLabel', () {
      test('turns the label of an Image into a FAT one', () {
        const cases = {
          'CCCOMA_X64FRE_EN-US_DV9': 'CCCOMA_X64F',
          'win 11': 'WIN 11',
          'a.b:c': 'A_B_C',
          'Wïn': 'W_N',
          '   ': VolumeLabel.fallback,
          '': VolumeLabel.fallback,
        };

        for (final MapEntry(key: imageLabel, value: expected)
            in cases.entries) {
          expect(
            VolumeLabel.fromImageLabel(imageLabel),
            const VolumeLabel('').copyWith(value: expected),
            reason: imageLabel,
          );
        }
      });

      test('falls back to a plain label for an Image without one', () {
        expect(
          VolumeLabel.fromImageLabel(null),
          const VolumeLabel(VolumeLabel.fallback),
        );
      });

      test('always gives a label FAT32 accepts', () {
        const labels = [
          'CCCOMA_X64FRE_EN-US_DV9',
          'a.b:c',
          'Wïn',
          '"*+,./:;<=>?[]|',
        ];

        for (final label in labels) {
          expect(
            VolumeLabel.fromImageLabel(label).error,
            isNull,
            reason: label,
          );
        }
      });
    });

    group('error', () {
      test('accepts what FAT32 accepts', () {
        for (final value in [
          'WINDOWS',
          'MY STICK',
          'A',
          '12345678901',
          'win_11-x',
        ]) {
          expect(VolumeLabel(value).error, isNull, reason: value);
          expect(VolumeLabel(value).isValid, isTrue, reason: value);
        }
      });

      test('refuses an empty or blank label', () {
        for (final value in ['', '   ']) {
          expect(
            VolumeLabel(value).error,
            VolumeLabelError.empty,
            reason: value,
          );
          expect(VolumeLabel(value).isValid, isFalse, reason: value);
        }
      });

      test('refuses a label over 11 characters', () {
        expect(VolumeLabel('A' * 12).error, VolumeLabelError.tooLong);
      });

      test('refuses forbidden and non ASCII characters', () {
        for (final value in [
          'A.B',
          'A:B',
          'A/B',
          r'A\B',
          'A*B',
          'A?B',
          'A|B',
          'Wïn',
          'a\tb',
        ]) {
          expect(
            VolumeLabel(value).error,
            VolumeLabelError.forbiddenCharacter,
            reason: value,
          );
        }
      });
    });
  });
}
