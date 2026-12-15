import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/regional_settings_error.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/services/dto/regional_settings/regional_settings_dto.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/local/ffi/native_regional_settings.dart';
import 'package:fluoro/services/local/regional_settings/regional_settings_service.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:talker/talker.dart';

import 'get_regional_settings_service_test.mocks.dart';

@GenerateMocks([
  FluoroLibrary,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockFluoroLibrary fluoroLibrary;

  RegionalSettingsService serviceOn({required bool windows}) =>
      RegionalSettingsServiceImpl(
        fluoroLibrary: fluoroLibrary,
        regionalSettingsMapper: const RegionalSettingsMapperImpl(),
        isWindowsHost: windows,
        logger: logger,
      );

  setUp(() {
    logger = MockTalker();
    fluoroLibrary = MockFluoroLibrary();
  });

  group('get', () {
    test('maps what the native library read from the Windows user', () async {
      when(fluoroLibrary.currentRegionalSettings()).thenAnswer(
        (_) async => const NativeRegionalSettings(
          language: 'it-IT',
          inputLocale: '0410:00000410',
          timeZone: 'W. Europe Standard Time',
        ),
      );

      final result = await serviceOn(windows: true).get();

      expect(
        result,
        const RegionalSettingsDTO(
          language: 'it-IT',
          inputLocale: '0410:00000410',
          timeZone: 'W. Europe Standard Time',
        ),
      );
    });

    test('is null, and never asks the library, when the host is not Windows',
        () async {
      final result = await serviceOn(windows: false).get();

      expect(result, isNull);
      verifyNever(fluoroLibrary.currentRegionalSettings());
    });

    test('is null when the library says there is no Windows user', () async {
      when(fluoroLibrary.currentRegionalSettings())
          .thenAnswer((_) async => null);

      expect(await serviceOn(windows: true).get(), isNull);
    });

    test('rethrows the error of the library after logging it', () async {
      final error = RegionalSettingsError(RegionalSettingsErrorReason.unavailable);
      when(fluoroLibrary.currentRegionalSettings()).thenThrow(error);

      await expectLater(
        serviceOn(windows: true).get(),
        throwsA(error),
      );
    });
  });
}
