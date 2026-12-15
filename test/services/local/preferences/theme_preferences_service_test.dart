import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:talker/talker.dart';

import 'theme_preferences_service_test.mocks.dart';

/// Test case for the class PreferencesServiceImpl
@GenerateMocks([], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late Future<SharedPreferences> sharedPrefs;
  late MockTalker logger;

  late PreferencesService service;

  setUp(() {
    SharedPreferences.setMockInitialValues({});
    sharedPrefs = SharedPreferences.getInstance();

    logger = MockTalker();

    service = PreferencesServiceImpl(
      sharedPreferences: sharedPrefs,
      logger: logger,
    );
  });

  group('[PreferencesService] Testing theme', () {
    test('test get theme (default)', () async {
      expect(await service.theme, ThemeMode.system);
    });

    test('test get theme', () async {
      (await sharedPrefs).setString('theme', ThemeMode.system.name);

      expect(await service.theme, ThemeMode.system);
    });
  });
}
