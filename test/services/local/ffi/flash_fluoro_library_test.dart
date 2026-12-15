import 'dart:io';

import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/local/ffi/native_flash_request.dart';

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

  group('flash', () {
    test('refuses a partition scheme the core does not know', () async {
      final file = writeHybridLinuxIso(directory, label: 'FLASH');

      await expectLater(
        library.flash(NativeFlashRequest(
          imagePath: file.path,
          driveId: 'no-such-drive-${faker.guid.guid()}',
          verify: false,
          removeRequirements: false,
          removeOnlineAccount: false,
          skipPrivacyQuestions: false,
          disableBitLocker: false,
          partitionScheme: 7,
        )),
        emitsInOrder([
          emitsError(FlashError(FlashErrorReason.internal)),
          emitsDone,
        ]),
      );
    });

    test('hands the options of an Extract Flash to the core', () async {
      final file = writeHybridLinuxIso(directory, label: 'FLASH');

      await expectLater(
        library.flash(NativeFlashRequest(
          imagePath: file.path,
          driveId: 'no-such-drive-${faker.guid.guid()}',
          verify: false,
          removeRequirements: false,
          removeOnlineAccount: false,
          skipPrivacyQuestions: false,
          disableBitLocker: false,
          localAccountName: 'Ada',
          partitionScheme: 1,
          volumeLabel: 'MY STICK',
        )),
        emitsInOrder([
          anything,
          emitsError(FlashError(FlashErrorReason.driveNotFound)),
          emitsDone,
        ]),
      );
    });

    test('ends with a FlashError when the Drive is not connected', () async {
      final file = writeHybridLinuxIso(directory, label: 'FLASH');

      await expectLater(
        library.flash(NativeFlashRequest(
          imagePath: file.path,
          driveId: 'no-such-drive-${faker.guid.guid()}',
          verify: faker.randomGenerator.boolean(),
          removeRequirements: faker.randomGenerator.boolean(),
          removeOnlineAccount: faker.randomGenerator.boolean(),
          skipPrivacyQuestions: faker.randomGenerator.boolean(),
          disableBitLocker: faker.randomGenerator.boolean(),
          localAccountName: faker.randomGenerator.boolean() ? 'Ada' : null,
          partitionScheme: 0,
        )),
        emitsInOrder([
          anything,
          emitsError(FlashError(FlashErrorReason.driveNotFound)),
          emitsDone,
        ]),
      );
    });

    test('cancelling a Flash that is not running does nothing', () async {
      await library.cancelFlash('no-such-drive-${faker.guid.guid()}');
    });
  });
}
