import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/repositories/preferences_repository.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:talker/talker.dart';

import 'verify_after_flash_preferences_repository_test.mocks.dart';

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

  group('verifyAfterFlash', () {
    late bool value;

    setUp(() {
      value = faker.randomGenerator.boolean();
    });

    test('returns what the service reads', () async {
      when(service.verifyAfterFlash).thenAnswer((_) async => value);

      expect(await repository.verifyAfterFlash, value);

      verify(service.verifyAfterFlash);
    });

    test('wraps the failure of the service in a RepositoryError', () async {
      final error = Exception();
      when(service.verifyAfterFlash).thenThrow(error);

      try {
        await repository.verifyAfterFlash;
        fail('Should have thrown an exception');
      } catch (e) {
        expect(e, RepositoryError(error));
      }

      verify(service.verifyAfterFlash);
    });
  });
}
