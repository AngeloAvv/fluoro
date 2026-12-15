import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/misc/mappers/flash_mapper.dart';
import 'package:fluoro/misc/mappers/flash_phase_mapper.dart';
import 'package:fluoro/misc/mappers/partition_scheme_mapper.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/services/dto/flash/delete_flash_dto.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/local/flash/flash_service.dart';
import 'package:talker/talker.dart';

import 'delete_flash_service_test.mocks.dart';

@GenerateMocks([
  FluoroLibrary,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockFluoroLibrary fluoroLibrary;

  late FlashService service;

  late DeleteFlashDTO params;

  setUp(() {
    logger = MockTalker();
    fluoroLibrary = MockFluoroLibrary();

    service = FlashServiceImpl(
      fluoroLibrary: fluoroLibrary,
      flashMapper: const FlashMapperImpl(
        flashPhaseMapper: FlashPhaseMapperImpl(),
        partitionSchemeMapper: PartitionSchemeMapperImpl(),
        regionalSettingsMapper: RegionalSettingsMapperImpl(),
      ),
      logger: logger,
    );
  });

  group('delete', () {
    setUp(() {
      params = DeleteFlashDTO(driveId: faker.guid.guid());
    });

    test('asks the native library to cancel the Flash onto the Drive', () async {
      when(fluoroLibrary.cancelFlash(params.driveId)).thenAnswer((_) async {});

      await service.delete(params);

      verify(fluoroLibrary.cancelFlash(params.driveId));
    });

    test('logs and rethrows the failure', () async {
      final error = FlashError(FlashErrorReason.internal);
      when(fluoroLibrary.cancelFlash(params.driveId)).thenThrow(error);

      try {
        await service.delete(params);
        fail('Should have thrown an exception');
      } catch (e) {
        expect(e, error);
      }

      verify(fluoroLibrary.cancelFlash(params.driveId));
    });
  });
}
