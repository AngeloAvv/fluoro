import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/customization_mapper.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/customization/edit_customization.dart';
import 'package:fluoro/repositories/customization_repository.dart';
import 'package:fluoro/services/dto/customization/customization_dto.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:talker/talker.dart';

import '../../fixtures/models/customization/customization_fixture_factory.dart';
import 'edit_customization_repository_test.mocks.dart';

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

  group('edit', () {
    late Customization customization;
    late CustomizationDTO dto;

    setUp(() {
      customization = CustomizationFixture.factory().makeSingle();
      dto = CustomizationDTO(
        removeRequirements: customization.removeRequirements,
        removeOnlineAccount: customization.removeOnlineAccount,
        skipPrivacyQuestions: customization.skipPrivacyQuestions,
        disableBitLocker: customization.disableBitLocker,
        createLocalAccount: customization.createLocalAccount,
        localAccountName: customization.localAccountName,
        applyRegionalSettings: customization.applyRegionalSettings,
      );
    });

    test('hands the service every option and returns the Customization',
        () async {
      when(service.setCustomization(dto)).thenAnswer((_) async {});

      final result = await repository.edit(
        EditCustomization(customization: customization),
      );

      expect(result, customization);
      verify(service.setCustomization(dto));
    });

    test('wraps the failure of the service in a RepositoryError', () async {
      when(service.setCustomization(dto)).thenThrow(Exception());

      await expectLater(
        repository.edit(EditCustomization(customization: customization)),
        throwsA(RepositoryError(Exception())),
      );
    });
  });
}
