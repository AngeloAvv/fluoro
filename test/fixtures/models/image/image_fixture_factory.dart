import 'package:data_fixture_dart/data_fixture_dart.dart' hide Image;
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';

extension ImageFixture on Image {
  static ImageFixtureFactory factory() => ImageFixtureFactory();
}

class ImageFixtureFactory extends FixtureFactory<Image> {
  @override
  FixtureDefinition<Image> definition() => define(
        (faker, [int index = 0]) => Image(
          path: '/${faker.lorem.word()}/${faker.lorem.word()}.iso',
          kind: faker.randomGenerator.element(ImageKind.values),
          sizeBytes: faker.randomGenerator.integer(4000000000, min: 1),
          volumeLabel: faker.lorem.word(),
        ),
      );
}
