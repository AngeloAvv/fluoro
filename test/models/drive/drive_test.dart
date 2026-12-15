import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/image/image.dart';

import '../../fixtures/models/drive/drive_fixture_factory.dart';
import '../../fixtures/models/image/image_fixture_factory.dart';

void main() {
  const gib = 1024 * 1024 * 1024;

  late Drive drive;
  late Image image;

  setUp(() {
    drive = DriveFixture.factory().makeSingle().copyWith(sizeBytes: 16 * gib);
    image = ImageFixture.factory().makeSingle().copyWith(sizeBytes: 4 * gib);
  });

  group('Drive', () {
    test('is external when removable or USB, internal otherwise', () {
      expect(drive.copyWith(removable: true, usb: false).isExternal, isTrue);
      expect(drive.copyWith(removable: false, usb: true).isExternal, isTrue);
      expect(drive.copyWith(removable: false, usb: false).isExternal, isFalse);
    });

    test('is large only above 128 GB', () {
      expect(drive.copyWith(sizeBytes: 128 * gib).isLarge, isFalse);
      expect(drive.copyWith(sizeBytes: 128 * gib + 1).isLarge, isTrue);
    });

    test('is too small for an Image bigger than itself', () {
      expect(drive.copyWith(sizeBytes: image.sizeBytes - 1).isTooSmallFor(image), isTrue);
      expect(drive.copyWith(sizeBytes: image.sizeBytes).isTooSmallFor(image), isFalse);
    });

    test('can be chosen unless it is the system disk or too small', () {
      expect(drive.isSelectableFor(image), isTrue);
      expect(drive.copyWith(system: true).isSelectableFor(image), isFalse);
      expect(drive.copyWith(sizeBytes: 1).isSelectableFor(image), isFalse);
    });

    test('formats its size in binary units', () {
      expect(drive.formattedSize, '16.0 GB');
    });
  });
}
