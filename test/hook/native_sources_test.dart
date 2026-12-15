import 'dart:io';

import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../hook/native_sources.dart';

void main() {
  late Directory nativeDir;
  late String crate;
  late String subfolder;
  late String fileName;

  setUp(() {
    crate = faker.lorem.word();
    subfolder = faker.lorem.word();
    fileName = '${faker.lorem.word()}.rs';
    nativeDir = Directory.systemTemp.createTempSync('fluoro_native_sources');
    File('${nativeDir.path}/$crate/src/$subfolder/$fileName')
      ..createSync(recursive: true)
      ..writeAsStringSync('fn a() {}');
    File('${nativeDir.path}/$crate/target/debug/ignored.rs')
      ..createSync(recursive: true)
      ..writeAsStringSync('');
  });

  tearDown(() => nativeDir.deleteSync(recursive: true));

  group('when listing the sources the Flutter build hook depends on', () {
    test(
      'a file in a sub-folder of a crate is listed itself, because the build '
      'tooling hashes a directory by the names of its direct children only',
      () {
        final sources = nativeSources(nativeDir.uri, [crate]);

        expect(
          sources.map((uri) => uri.toFilePath()),
          contains('${nativeDir.path}/$crate/src/$subfolder/$fileName'),
        );
      },
    );

    test('the cargo target directory of a crate is left out', () {
      final sources = nativeSources(nativeDir.uri, [crate]);

      expect(
        sources.where((uri) => uri.path.contains('/target/')),
        isEmpty,
      );
    });
  });
}
