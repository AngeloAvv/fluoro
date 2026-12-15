import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/models/drive/drive.dart';

extension DriveFixture on Drive {
  static DriveFixtureFactory factory() => DriveFixtureFactory();
}

class DriveFixtureFactory extends FixtureFactory<Drive> {
  @override
  FixtureDefinition<Drive> definition() => define(
        (faker, [int index = 0]) => Drive(
          id: faker.guid.guid(),
          name: faker.lorem.words(2).join(' '),
          sizeBytes: faker.randomGenerator.integer(4000000000, min: 1000000000),
          devicePath: '/dev/sd${faker.randomGenerator.string(1, min: 1)}',
          removable: true,
          usb: true,
          system: false,
        ),
      );
}
