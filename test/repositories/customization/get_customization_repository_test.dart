import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/customization_mapper.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/customization/get_customization.dart';
import 'package:fluoro/repositories/customization_repository.dart';
import 'package:fluoro/services/dto/customization/customization_dto.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:talker/talker.dart';

import '../../fixtures/services/dto/customization/customization_dto_fixture_factory.dart';
import 'get_customization_repository_test.mocks.dart';

@GenerateMocks([
  PreferencesService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockPreferencesService service;

  late CustomizationRepository repository;

  setUp(() {
    logger = MockTalker();
    service = MockPreferencesService();

    repository = CustomizationRepositoryImpl(
      preferencesService: service,
      customizationMapper: const CustomizationMapperImpl(),
      logger: logger,
    );
  });

  group('get', () {
    test('maps what the service stored to a Customization', () async {
      final dto = CustomizationDTOFixture.factory().makeSingle();
      when(service.customization).thenAnswer((_) async => dto);

      final result = await repository.get(const GetCustomization());

      expect(
        result,
        Customization(
          removeRequirements: dto.removeRequirements,
          removeOnlineAccount: dto.removeOnlineAccount,
          skipPrivacyQuestions: dto.skipPrivacyQuestions,
          disableBitLocker: dto.disableBitLocker,
          createLocalAccount: dto.createLocalAccount,
          localAccountName: dto.localAccountName,
          applyRegionalSettings: dto.applyRegionalSettings,
        ),
      );
    });

    test('the first-run defaults of the service are those of the model',
        () async {
      when(service.customization).thenAnswer(
        (_) async => const CustomizationDTO(
          removeRequirements: true,
          removeOnlineAccount: true,
          skipPrivacyQuestions: true,
          disableBitLocker: false,
          createLocalAccount: false,
          localAccountName: '',
          applyRegionalSettings: false,
        ),
      );

      expect(
        await repository.get(const GetCustomization()),
        const Customization(),
      );
    });

    test('wraps the failure of the service in a RepositoryError', () async {
      when(service.customization).thenThrow(Exception());

      await expectLater(
        repository.get(const GetCustomization()),
        throwsA(RepositoryError(Exception())),
      );
    });
  });
}
