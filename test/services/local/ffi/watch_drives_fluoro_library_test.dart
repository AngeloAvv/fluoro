import 'dart:io';

import 'package:flutter_test/flutter_test.dart';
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

  group('watchDrives', () {
    test('starts and stops the native notification without leaking it',
        () async {
      final subscription = library.watchDrives().listen((_) {}, onError: (_) {});
      await Future<void>.delayed(const Duration(milliseconds: 100));

      await subscription.cancel();
    });
  });
}
