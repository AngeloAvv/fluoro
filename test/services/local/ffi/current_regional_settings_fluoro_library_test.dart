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

  group('currentRegionalSettings', () {
    test('is nothing on a host that is not Windows', () async {
      expect(await library.currentRegionalSettings(), isNull);
    }, skip: Platform.isWindows ? 'the host is Windows' : false);

    test('reads the language, keyboard and time zone of the user on Windows',
        () async {
      final settings = await library.currentRegionalSettings();

      expect(settings, isNotNull);
      expect(settings!.language, isNotEmpty);
      expect(settings.inputLocale, matches(RegExp(r'^[0-9A-F]{4}:[0-9A-F]{8}$')));
      expect(settings.timeZone, isNotEmpty);
    }, skip: Platform.isWindows ? false : 'the host is not Windows');
  });
}
