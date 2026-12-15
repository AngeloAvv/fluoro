import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/drive_error.dart';
import 'package:fluoro/misc/mappers/drive_mapper.dart';
import 'package:fluoro/services/dto/drive/drive_dto.dart';
import 'package:fluoro/services/local/drive/drive_service.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/local/ffi/native_drive.dart';
import 'package:talker/talker.dart';

import '../../../fixtures/services/local/ffi/native_drive_fixture_factory.dart';
import 'watch_drive_service_test.mocks.dart';

@GenerateMocks([
  FluoroLibrary,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockFluoroLibrary fluoroLibrary;

  late DriveService service;

  late NativeDrive first;
  late NativeDrive second;
  late DriveDTO firstDto;
  late DriveDTO secondDto;

  DriveDTO dtoOf(NativeDrive drive) => DriveDTO(
        id: drive.id,
        name: drive.name,
        sizeBytes: drive.sizeBytes,
        devicePath: drive.devicePath,
        removable: drive.removable,
        usb: drive.usb,
        system: drive.system,
      );

  setUp(() {
    logger = MockTalker();
    fluoroLibrary = MockFluoroLibrary();

    service = DriveServiceImpl(
      fluoroLibrary: fluoroLibrary,
      driveMapper: const DriveMapperImpl(),
      logger: logger,
    );

    first = NativeDriveFixture.factory().makeSingle();
    second = NativeDriveFixture.factory().makeSingle();
    firstDto = dtoOf(first);
    secondDto = dtoOf(second);
  });

  group('watch', () {
    test('emits the Drives, then the Drives again after each change', () async {
      final changes = StreamController<void>();
      when(fluoroLibrary.watchDrives()).thenAnswer((_) => changes.stream);
      final lists = [
        [first],
        [first, second],
      ];
      when(fluoroLibrary.listDrives()).thenAnswer((_) async => lists.removeAt(0));

      final emitted = <List<DriveDTO>>[];
      final subscription = service.watch().listen(emitted.add);
      await pumpEventQueue();
      changes.add(null);
      await pumpEventQueue();

      expect(emitted, [
        [firstDto],
        [firstDto, secondDto],
      ]);
      verify(fluoroLibrary.listDrives()).called(2);

      await subscription.cancel();
      await changes.close();
    });

    test('rethrows what the native library throws', () async {
      final error = DriveError(DriveErrorReason.unavailable);
      when(fluoroLibrary.watchDrives()).thenAnswer((_) => const Stream.empty());
      when(fluoroLibrary.listDrives()).thenThrow(error);

      await expectLater(service.watch(), emitsError(error));
    });
  });
}
