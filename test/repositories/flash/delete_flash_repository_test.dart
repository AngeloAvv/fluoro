import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/flash_mapper.dart';
import 'package:fluoro/misc/mappers/flash_phase_mapper.dart';
import 'package:fluoro/misc/mappers/partition_scheme_mapper.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/models/flash/delete_flash.dart';
import 'package:fluoro/repositories/flash_repository.dart';
import 'package:fluoro/services/dto/flash/delete_flash_dto.dart';
import 'package:fluoro/services/local/flash/flash_service.dart';
import 'package:talker/talker.dart';

import '../../fixtures/models/flash/delete_flash_fixture_factory.dart';
import 'delete_flash_repository_test.mocks.dart';

@GenerateMocks([
  FlashService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockFlashService flashService;

  late FlashRepository repository;

  late DeleteFlash params;
  late DeleteFlashDTO dtoParams;

  setUp(() {
    logger = MockTalker();
    flashService = MockFlashService();

    repository = FlashRepositoryImpl(
      flashService: flashService,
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
      params = DeleteFlashFixture.factory().makeSingle();
      dtoParams = DeleteFlashDTO(driveId: params.drive.id);
    });

    test('asks the service to cancel the Flash onto the Drive id', () async {
      when(flashService.delete(dtoParams)).thenAnswer((_) async {});

      await repository.delete(params);

      verify(flashService.delete(dtoParams));
    });

    test('wraps the failure in a RepositoryError', () async {
      final error = FlashError(FlashErrorReason.internal);
      when(flashService.delete(dtoParams)).thenThrow(error);

      try {
        await repository.delete(params);
        fail('Should have thrown an exception');
      } catch (e) {
        expect(e, RepositoryError(error));
      }

      verify(flashService.delete(dtoParams));
    });
  });
}
