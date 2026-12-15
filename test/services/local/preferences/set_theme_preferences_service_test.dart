import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:talker/talker.dart';

import 'set_theme_preferences_service_test.mocks.dart';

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

  group('[PreferencesService] Testing setTheme', () {
    test('test setTheme', () async {
      expect((await sharedPrefs).getString('theme'), isNull);

      await service.setTheme(ThemeMode.system);

      expect((await sharedPrefs).getString('theme'), ThemeMode.system.name);
    });
  });
}
