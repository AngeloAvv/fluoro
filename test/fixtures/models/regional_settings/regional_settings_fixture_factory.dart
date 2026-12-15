import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';

extension RegionalSettingsFixture on RegionalSettings {
  static RegionalSettingsFixtureFactory factory() =>
      RegionalSettingsFixtureFactory();
}

class RegionalSettingsFixtureFactory
    extends FixtureFactory<RegionalSettings> {
  @override
  FixtureDefinition<RegionalSettings> definition() => define(
        (faker, [int index = 0]) => RegionalSettings(
          language: 'it-IT',
          inputLocale: '0410:00000410',
          timeZone: 'W. Europe Standard Time ${faker.randomGenerator.integer(9)}',
        ),
      );
}
