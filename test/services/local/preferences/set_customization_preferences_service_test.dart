import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/services/dto/customization/customization_dto.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:mockito/annotations.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:talker/talker.dart';

import 'set_customization_preferences_service_test.mocks.dart';

@GenerateMocks([], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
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

  group('setCustomization', () {
    test('stores every option, the name included, under its own key', () async {
      const value = CustomizationDTO(
        removeRequirements: false,
        removeOnlineAccount: false,
        skipPrivacyQuestions: false,
        disableBitLocker: true,
        createLocalAccount: true,
        localAccountName: 'Ada',
        applyRegionalSettings: true,
      );

      await service.setCustomization(value);

      final prefs = await sharedPreferences;
      expect(prefs.getBool('customization.removeRequirements'), isFalse);
      expect(prefs.getBool('customization.removeOnlineAccount'), isFalse);
      expect(prefs.getBool('customization.skipPrivacyQuestions'), isFalse);
      expect(prefs.getBool('customization.disableBitLocker'), isTrue);
      expect(prefs.getBool('customization.createLocalAccount'), isTrue);
      expect(prefs.getString('customization.localAccountName'), 'Ada');
      expect(prefs.getBool('customization.applyRegionalSettings'), isTrue);
    });

    test('keeps the name while the account is off, for the next time', () async {
      await service.setCustomization(
        const CustomizationDTO(
          removeRequirements: true,
          removeOnlineAccount: true,
          skipPrivacyQuestions: true,
          disableBitLocker: false,
          createLocalAccount: false,
          localAccountName: 'Ada',
          applyRegionalSettings: false,
        ),
      );

      final restored = await service.customization;
      expect(restored.createLocalAccount, isFalse);
      expect(restored.localAccountName, 'Ada');
    });
  });
}
