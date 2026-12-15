import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/drive_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/drive_mapper.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/repositories/drive_repository.dart';
import 'package:fluoro/services/dto/drive/drive_dto.dart';
import 'package:fluoro/services/local/drive/drive_service.dart';
import 'package:talker/talker.dart';

import '../../fixtures/services/dto/drive/drive_dto_fixture_factory.dart';
import 'watch_drive_repository_test.mocks.dart';

@GenerateMocks([
  DriveService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockDriveService driveService;

  late DriveRepository repository;

  late DriveDTO dto;

  setUp(() {
    logger = MockTalker();
    driveService = MockDriveService();

    repository = DriveRepositoryImpl(
      driveService: driveService,
      driveMapper: const DriveMapperImpl(),
      logger: logger,
    );

    dto = DriveDTOFixture.factory().makeSingle();
  });

  group('watch', () {
    test('maps every list of DTOs to Drives', () async {
      when(driveService.watch()).thenAnswer(
        (_) => Stream.value([dto]),
      );

      await expectLater(
        repository.watch(),
        emits([
        Drive(
          id: dto.id,
          name: dto.name,
          sizeBytes: dto.sizeBytes,
          devicePath: dto.devicePath,
          removable: dto.removable,
          usb: dto.usb,
          system: dto.system,
        ),
        ]),
      );
      verify(driveService.watch());
    });

    test('wraps the failure in a RepositoryError', () async {
      final error = DriveError(DriveErrorReason.unavailable);
      when(driveService.watch()).thenAnswer((_) => Stream.error(error));

      await expectLater(repository.watch(), emitsError(RepositoryError(error)));

      verify(driveService.watch());
    });
  });
}
