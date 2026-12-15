import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/services/dto/customization/customization_dto.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:mockito/annotations.dart';
import 'package:shared_preferences/shared_preferences.dart';
import 'package:talker/talker.dart';

import '../../../fixtures/services/dto/customization/customization_dto_fixture_factory.dart';
import 'customization_preferences_service_test.mocks.dart';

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

  group('customization', () {
    test('has the first-run defaults when nothing was stored', () async {
      expect(
        await service.customization,
        const CustomizationDTO(
          removeRequirements: true,
          removeOnlineAccount: true,
          skipPrivacyQuestions: true,
          disableBitLocker: false,
          createLocalAccount: false,
          localAccountName: '',
          applyRegionalSettings: false,
        ),
      );
    });

    test('returns every stored option', () async {
      final stored = CustomizationDTOFixture.factory().makeSingle();
      await service.setCustomization(stored);

      expect(await service.customization, stored);
    });
  });
}
