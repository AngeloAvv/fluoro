import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/services/dto/regional_settings/regional_settings_dto.dart';

extension RegionalSettingsDTOFixture on RegionalSettingsDTO {
  static RegionalSettingsDTOFixtureFactory factory() =>
      RegionalSettingsDTOFixtureFactory();
}

class RegionalSettingsDTOFixtureFactory
    extends FixtureFactory<RegionalSettingsDTO> {
  @override
  FixtureDefinition<RegionalSettingsDTO> definition() => define(
        (faker, [int index = 0]) => RegionalSettingsDTO(
          language: 'de-DE',
          inputLocale: '0407:00000407',
          timeZone: 'W. Europe Standard Time ${faker.randomGenerator.integer(9)}',
        ),
      );
}
