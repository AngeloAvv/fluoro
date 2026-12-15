import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/flash_mapper.dart';
import 'package:fluoro/misc/mappers/flash_phase_mapper.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/misc/mappers/partition_scheme_mapper.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/models/flash/create_flash.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/services/dto/regional_settings/regional_settings_dto.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/models/flash/flash_phase.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/repositories/flash_repository.dart';
import 'package:fluoro/services/dto/flash/create_flash_dto.dart';
import 'package:fluoro/services/dto/flash/flash_progress_dto.dart';
import 'package:fluoro/services/local/flash/flash_service.dart';
import 'package:talker/talker.dart';

import '../../fixtures/models/flash/create_flash_fixture_factory.dart';
import 'create_flash_repository_test.mocks.dart';

@GenerateMocks([
  FlashService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockFlashService flashService;

  late FlashRepository repository;

  late CreateFlash params;
  late CreateFlashDTO dtoParams;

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

    params = CreateFlashFixture.factory().makeSingle().copyWith(
      customization: const Customization(
        removeRequirements: true,
        removeOnlineAccount: false,
        skipPrivacyQuestions: true,
        disableBitLocker: false,
        createLocalAccount: true,
        localAccountName: 'Ada',
      ),
    );
    dtoParams = CreateFlashDTO(
      imagePath: params.image.path,
      driveId: params.drive.id,
      verify: params.verify,
      removeRequirements: params.customization.removeRequirements,
      removeOnlineAccount: params.customization.removeOnlineAccount,
      skipPrivacyQuestions: params.customization.skipPrivacyQuestions,
      disableBitLocker: params.customization.disableBitLocker,
      localAccountName: 'Ada',
      partitionScheme: switch (params.partitionScheme) {
        PartitionScheme.mbr => 0,
        PartitionScheme.gpt => 1,
      },
      volumeLabel: params.volumeLabel,
    );
  });

  group('create', () {
    test('asks the service with the Image path and the Drive id, mapping progress to models',
        () async {
      when(flashService.create(dtoParams)).thenAnswer(
        (_) => Stream.fromIterable(const [
          FlashProgressDTO(phase: 0, bytesDone: 0, bytesTotal: 0, elapsedMs: 0),
          FlashProgressDTO(phase: 1, bytesDone: 50, bytesTotal: 100, elapsedMs: 2500),
          FlashProgressDTO(phase: 3, bytesDone: 10, bytesTotal: 20, elapsedMs: 100),
          FlashProgressDTO(phase: 2, bytesDone: 0, bytesTotal: 0, elapsedMs: 0),
        ]),
      );

      final result = await repository.create(params).toList();

      expect(result, const [
        FlashProgress(phase: FlashPhase.preparing),
        FlashProgress(
          phase: FlashPhase.writing,
          bytesDone: 50,
          bytesTotal: 100,
          elapsed: Duration(milliseconds: 2500),
        ),
        FlashProgress(
          phase: FlashPhase.verifying,
          bytesDone: 10,
          bytesTotal: 20,
          elapsed: Duration(milliseconds: 100),
        ),
        FlashProgress(phase: FlashPhase.finishing),
      ]);
      verify(flashService.create(dtoParams));
    });

    test('hands the regional settings of the Windows user to the service', () async {
      const dto = RegionalSettingsDTO(
        language: 'it-IT',
        inputLocale: '0410:00000410',
        timeZone: 'W. Europe Standard Time',
      );
      when(flashService.create(dtoParams.copyWith(regionalSettings: dto)))
          .thenAnswer((_) => const Stream.empty());
      final withRegional = params.copyWith(
        regionalSettings: const RegionalSettings(
          language: 'it-IT',
          inputLocale: '0410:00000410',
          timeZone: 'W. Europe Standard Time',
        ),
      );

      await repository.create(withRegional).toList();

      verify(flashService.create(dtoParams.copyWith(regionalSettings: dto)));
    });

    test('maps every wire phase of an Extract Flash to its phase', () async {
      when(flashService.create(dtoParams)).thenAnswer(
        (_) => Stream.fromIterable([
          for (final phase in [0, 8, 9, 4, 5, 6, 7, 3, 2])
            FlashProgressDTO(phase: phase, bytesDone: 0, bytesTotal: 0, elapsedMs: 0),
        ]),
      );

      final result = await repository.create(params).toList();

      expect(
        result.map((progress) => progress.phase),
        [
          FlashPhase.preparing,
          FlashPhase.customizing,
          FlashPhase.converting,
          FlashPhase.partitioning,
          FlashPhase.formatting,
          FlashPhase.copying,
          FlashPhase.splitting,
          FlashPhase.verifying,
          FlashPhase.finishing,
        ],
      );
    });

    test('wraps the failure in a RepositoryError', () async {
      final error = FlashError(FlashErrorReason.accessDenied);
      when(flashService.create(dtoParams))
          .thenAnswer((_) => Stream<FlashProgressDTO>.error(error));

      await expectLater(
        repository.create(params),
        emitsError(RepositoryError(error)),
      );

      verify(flashService.create(dtoParams));
    });

    test('returns an erroring stream when the service cannot even start', () async {
      final error = StateError('boom');
      when(flashService.create(dtoParams)).thenThrow(error);

      await expectLater(
        repository.create(params),
        emitsError(RepositoryError(error)),
      );
    });
  });
}
