import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/drive_error.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';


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

  group('listDrives', () {
    test('lists whole-disk Drives or reports the disk service unavailable',
        () async {
      try {
        final drives = await library.listDrives();

        expect(drives.every((drive) => drive.sizeBytes > 0), isTrue);
        expect(drives.every((drive) => drive.devicePath.startsWith('/dev/')), isTrue);
      } catch (error) {
        expect(error, DriveError(DriveErrorReason.unavailable));
      }
    });
  });
}
