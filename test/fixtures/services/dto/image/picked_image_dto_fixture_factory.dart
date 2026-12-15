import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/services/dto/image/picked_image_dto.dart';

extension PickedImageDTOFixture on PickedImageDTO {
  static PickedImageDTOFixtureFactory factory() =>
      PickedImageDTOFixtureFactory();
}

class PickedImageDTOFixtureFactory extends FixtureFactory<PickedImageDTO> {
  @override
  FixtureDefinition<PickedImageDTO> definition() => define(
        (faker, [int index = 0]) => PickedImageDTO(
          path: '/${faker.lorem.word()}/${faker.lorem.word()}.iso',
        ),
      );
}
