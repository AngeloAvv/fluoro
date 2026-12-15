import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/flash/volume_label.dart';
import 'package:fluoro/models/image/image_compression.dart';
import 'package:fluoro/models/image/image_kind.dart';

import '../../fixtures/models/image/image_fixture_factory.dart';

void main() {
  group('Image', () {
    test('name is the file name of the path', () {
      final image = ImageFixture.factory().makeSingle().copyWith(path: '/home/me/win11.iso');

      expect(image.name, 'win11.iso');
    });

    test('only a Windows installer has a Customization step', () {
      final image = ImageFixture.factory().makeSingle();

      expect(
        image.copyWith(kind: ImageKind.windowsInstaller).hasCustomization,
        isTrue,
      );
      expect(image.copyWith(kind: ImageKind.hybridLinux).hasCustomization, isFalse);
      expect(image.copyWith(kind: ImageKind.unknown).hasCustomization, isFalse);
    });

    test('a compressed Image is flagged, a plain one is not', () {
      final image = ImageFixture.factory().makeSingle();

      expect(image.copyWith(compression: ImageCompression.xz).isCompressed, isTrue);
      expect(image.copyWith(compression: ImageCompression.none).isCompressed, isFalse);
    });

    test('suggests its own label, as a FAT one, for the volume', () {
      final image = ImageFixture.factory().makeSingle().copyWith(
            volumeLabel: 'CCCOMA_X64FRE_EN-US_DV9',
          );

      expect(image.suggestedVolumeLabel, const VolumeLabel('CCCOMA_X64F'));
      expect(
        image.copyWith(volumeLabel: null).suggestedVolumeLabel,
        const VolumeLabel(VolumeLabel.fallback),
      );
    });

    test('only an Image of unknown kind needs a confirmation', () {
      final image = ImageFixture.factory().makeSingle();

      expect(image.copyWith(kind: ImageKind.unknown).needsConfirmation, isTrue);
      expect(image.copyWith(kind: ImageKind.hybridLinux).needsConfirmation, isFalse);
      expect(image.copyWith(kind: ImageKind.windowsInstaller).needsConfirmation, isFalse);
    });

    test('formattedSize uses the largest binary unit', () {
      final image = ImageFixture.factory().makeSingle();

      expect(image.copyWith(sizeBytes: 512).formattedSize, '512 B');
      expect(image.copyWith(sizeBytes: 1536).formattedSize, '1.5 KB');
      expect(image.copyWith(sizeBytes: 5 * 1024 * 1024 * 1024).formattedSize, '5.0 GB');
    });
  });
}
