import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/services/dto/customization/customization_dto.dart';

extension CustomizationDTOFixture on CustomizationDTO {
  static CustomizationDTOFixtureFactory factory() =>
      CustomizationDTOFixtureFactory();
}

class CustomizationDTOFixtureFactory
    extends FixtureFactory<CustomizationDTO> {
  @override
  FixtureDefinition<CustomizationDTO> definition() => define(
        (faker, [int index = 0]) => CustomizationDTO(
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
