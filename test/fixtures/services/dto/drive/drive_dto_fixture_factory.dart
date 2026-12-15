import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/services/dto/drive/drive_dto.dart';

extension DriveDTOFixture on DriveDTO {
  static DriveDTOFixtureFactory factory() => DriveDTOFixtureFactory();
}

class DriveDTOFixtureFactory extends FixtureFactory<DriveDTO> {
  @override
  FixtureDefinition<DriveDTO> definition() => define(
        (faker, [int index = 0]) => DriveDTO(
          id: faker.guid.guid(),
          name: faker.lorem.words(2).join(' '),
          sizeBytes: faker.randomGenerator.integer(4000000000, min: 1000000000),
          devicePath: '/dev/sd${faker.randomGenerator.string(1, min: 1)}',
          removable: faker.randomGenerator.boolean(),
          usb: faker.randomGenerator.boolean(),
          system: faker.randomGenerator.boolean(),
        ),
      );
}
