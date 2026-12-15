import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/repositories/preferences_repository.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:talker/talker.dart';

import 'set_verify_after_flash_preferences_repository_test.mocks.dart';

@GenerateMocks([
  PreferencesService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockPreferencesService service;

  late PreferencesRepository repository;

  setUp(() {
    logger = MockTalker();
    service = MockPreferencesService();

    repository = PreferencesRepositoryImpl(
      preferencesService: service,
      logger: logger,
    );
  });

  group('setVerifyAfterFlash', () {
    late bool value;

    setUp(() {
      value = faker.randomGenerator.boolean();
    });

    test('hands the choice to the service', () async {
      when(service.setVerifyAfterFlash(value)).thenAnswer((_) async {});

      await repository.setVerifyAfterFlash(value);

      verify(service.setVerifyAfterFlash(value));
    });

    test('wraps the failure of the service in a RepositoryError', () async {
      final error = Exception();
      when(service.setVerifyAfterFlash(value)).thenThrow(error);

      try {
        await repository.setVerifyAfterFlash(value);
        fail('Should have thrown an exception');
      } catch (e) {
        expect(e, RepositoryError(error));
      }

      verify(service.setVerifyAfterFlash(value));
    });
  });
}
