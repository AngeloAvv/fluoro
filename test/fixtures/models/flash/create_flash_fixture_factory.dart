import 'package:data_fixture_dart/data_fixture_dart.dart' hide Image;
import 'package:fluoro/models/flash/create_flash.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';

import '../customization/customization_fixture_factory.dart';
import '../drive/drive_fixture_factory.dart';
import '../image/image_fixture_factory.dart';

extension CreateFlashFixture on CreateFlash {
  static CreateFlashFixtureFactory factory() => CreateFlashFixtureFactory();
}

class CreateFlashFixtureFactory extends FixtureFactory<CreateFlash> {
  @override
  FixtureDefinition<CreateFlash> definition() => define(
        (faker, [int index = 0]) => CreateFlash(
          image: ImageFixture.factory().makeSingle(),
          drive: DriveFixture.factory().makeSingle(),
          verify: faker.randomGenerator.boolean(),
          customization: CustomizationFixture.factory().makeSingle(),
          partitionScheme: faker.randomGenerator.element(PartitionScheme.values),
          volumeLabel: faker.lorem.word(),
        ),
      );
}
