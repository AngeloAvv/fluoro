import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/services/dto/image/image_dto.dart';

extension ImageDTOFixture on ImageDTO {
  static ImageDTOFixtureFactory factory() => ImageDTOFixtureFactory();
}

class ImageDTOFixtureFactory extends FixtureFactory<ImageDTO> {
  @override
  FixtureDefinition<ImageDTO> definition() => define(
        (faker, [int index = 0]) => ImageDTO(
          path: '/${faker.lorem.word()}/${faker.lorem.word()}.iso',
          kind: faker.randomGenerator.integer(3),
          sizeBytes: faker.randomGenerator.integer(4000000000, min: 1),
          volumeLabel: faker.lorem.word(),
          installImagePath: faker.lorem.word(),
          installImageSizeBytes: faker.randomGenerator.integer(1000),
          compression: 0,
          sizeIsExact: true,
        ),
      );
}
