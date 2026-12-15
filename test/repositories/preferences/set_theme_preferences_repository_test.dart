import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/repositories/preferences_repository.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:talker/talker.dart';

import 'set_theme_preferences_repository_test.mocks.dart';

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

  group('setTheme', () {
    late ThemeMode mode;

    setUp(() {
      mode = faker.randomGenerator.element(ThemeMode.values);
    });

    test('setTheme performed successfully', () async {
      when(service.setTheme(mode)).thenAnswer((_) async {});

      await repository.setTheme(mode);

      verify(service.setTheme(mode));
    });

    test('setTheme throws error', () async {
      when(service.setTheme(mode)).thenThrow(Exception());

      await expectLater(
        () => repository.setTheme(mode),
        throwsA(RepositoryError(Exception())),
      );

      verify(service.setTheme(mode));
    });
  });
}
