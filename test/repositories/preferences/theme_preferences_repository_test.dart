import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/repositories/preferences_repository.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:talker/talker.dart';

import 'theme_preferences_repository_test.mocks.dart';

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
    service = MockPreferencesService();
    logger = MockTalker();

    repository = PreferencesRepositoryImpl(
      preferencesService: service,
      logger: logger,
    );
  });

  group('theme', () {
    late ThemeMode mode;

    setUp(() {
      mode = faker.randomGenerator.element(ThemeMode.values);
    });

    test('theme returned successfully', () async {
      when(service.theme).thenAnswer((_) async => mode);

      final result = await repository.theme;
      expect(result, mode);

      verify(service.theme);
    });

    test('theme throws error', () async {
      when(service.theme).thenThrow(Exception());

      await expectLater(
        () => repository.theme,
        throwsA(RepositoryError(Exception())),
      );

      verify(service.theme);
    });
  });
}
