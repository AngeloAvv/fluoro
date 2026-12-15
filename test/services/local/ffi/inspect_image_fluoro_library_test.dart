import 'dart:io';

import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/image_error.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';

import '../../../fixtures/image_fixtures.dart';

/// Smoke test: loads the real native library (built by the Flutter build hook) and
/// inspects a tiny fixture Image, proving the bindings and the bundling work.
void main() {
  late FluoroLibrary library;
  late Directory directory;

  setUp(() {
    library = FluoroLibraryImpl();
    directory = Directory.systemTemp.createTempSync('fluoro_ffi_');
  });

  tearDown(() => directory.deleteSync(recursive: true));

  group('inspectImage', () {
    late String label;

    setUp(() {
      label = faker.lorem.word().toUpperCase();
    });

    test('classifies a hybrid Linux ISO', () async {
      final file = writeHybridLinuxIso(directory, label: label);

      final info = await library.inspectImage(file.path);

      expect(info.path, file.path);
      expect(info.kind, 1);
      expect(info.sizeBytes, file.lengthSync());
      expect(info.volumeLabel, label);
      expect(info.installImagePath, isNull);
    });

    test('reports a gzip-compressed Image with its uncompressed size', () async {
      final iso = writeHybridLinuxIso(directory, label: label);
      final file = File('${directory.path}/linux.iso.gz')
        ..writeAsBytesSync(gzip.encode(iso.readAsBytesSync()));

      final info = await library.inspectImage(file.path);

      expect(info.compression, 2);
      expect(info.kind, 1);
      expect(info.sizeBytes, iso.lengthSync());
      expect(info.sizeIsExact, isTrue);
    });

    test('reports no compression for a plain Image', () async {
      final file = writeHybridLinuxIso(directory, label: label);

      final info = await library.inspectImage(file.path);

      expect(info.compression, 0);
      expect(info.sizeIsExact, isTrue);
    });

    test('rejects a file that is not a disk image', () async {
      final file = File('${directory.path}/notes.txt')
        ..writeAsStringSync(faker.lorem.sentence());

      try {
        await library.inspectImage(file.path);
        fail('Should have thrown an exception');
      } catch (error) {
        expect(error, ImageError(ImageErrorReason.notAnImage));
      }
    });

    test('reports a missing file as unreadable', () async {
      try {
        await library.inspectImage('${directory.path}/missing.iso');
        fail('Should have thrown an exception');
      } catch (error) {
        expect(error, ImageError(ImageErrorReason.unreadable));
      }
    });
  });
}
