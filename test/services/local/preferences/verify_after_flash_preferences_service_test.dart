import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:mockito/annotations.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:talker/talker.dart';

import 'verify_after_flash_preferences_service_test.mocks.dart';

@GenerateMocks([], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  const verifyAfterFlashKey = 'verifyAfterFlash';

  late Future<SharedPreferences> sharedPreferences;
  late MockTalker logger;

  late PreferencesService service;

  setUp(() {
    SharedPreferences.setMockInitialValues({});
    sharedPreferences = SharedPreferences.getInstance();
    logger = MockTalker();

    service = PreferencesServiceImpl(
      sharedPreferences: sharedPreferences,
      logger: logger,
    );
  });

  group('verifyAfterFlash', () {
    test('is on by default', () async {
      expect(await service.verifyAfterFlash, isTrue);
    });

    test('returns what was stored', () async {
      final stored = faker.randomGenerator.boolean();
      (await sharedPreferences).setBool(verifyAfterFlashKey, stored);

      expect(await service.verifyAfterFlash, stored);
    });
  });
}
