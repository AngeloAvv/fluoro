import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/models/customization/customization.dart';

extension CustomizationFixture on Customization {
  static CustomizationFixtureFactory factory() => CustomizationFixtureFactory();
}

class CustomizationFixtureFactory extends FixtureFactory<Customization> {
  @override
  FixtureDefinition<Customization> definition() => define(
        (faker, [int index = 0]) => Customization(
          removeRequirements: faker.randomGenerator.boolean(),
          removeOnlineAccount: faker.randomGenerator.boolean(),
          skipPrivacyQuestions: faker.randomGenerator.boolean(),
          disableBitLocker: faker.randomGenerator.boolean(),
          createLocalAccount: faker.randomGenerator.boolean(),
          localAccountName: faker.person.firstName(),
          applyRegionalSettings: faker.randomGenerator.boolean(),
        ),
      );
}
