import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/models/regional_settings/get_regional_settings.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/repositories/regional_settings_repository.dart';
import 'package:fluoro/services/local/regional_settings/regional_settings_service.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:talker/talker.dart';

import '../../fixtures/services/dto/regional_settings/regional_settings_dto_fixture_factory.dart';
import 'get_regional_settings_repository_test.mocks.dart';

@GenerateMocks([
  RegionalSettingsService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockRegionalSettingsService service;

  late RegionalSettingsRepository repository;

  setUp(() {
    logger = MockTalker();
    service = MockRegionalSettingsService();

    repository = RegionalSettingsRepositoryImpl(
      regionalSettingsService: service,
      regionalSettingsMapper: const RegionalSettingsMapperImpl(),
      logger: logger,
    );
  });

  group('get', () {
    test('maps the regional settings of the service to the model', () async {
      final dto = RegionalSettingsDTOFixture.factory().makeSingle();
      when(service.get()).thenAnswer((_) async => dto);

      final result = await repository.get(const GetRegionalSettings());

      expect(
        result,
        RegionalSettings(
          language: dto.language,
          inputLocale: dto.inputLocale,
          timeZone: dto.timeZone,
        ),
      );
    });

    test('is null when the service has none (the host is not Windows)',
        () async {
      when(service.get()).thenAnswer((_) async => null);

      expect(await repository.get(const GetRegionalSettings()), isNull);
    });

    test('wraps the failure of the service in a RepositoryError', () async {
      when(service.get()).thenThrow(Exception());

      await expectLater(
        repository.get(const GetRegionalSettings()),
        throwsA(RepositoryError(Exception())),
      );
    });
  });
}
