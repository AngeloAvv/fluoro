import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/services/dto/flash/flash_progress_dto.dart';

extension FlashProgressDTOFixture on FlashProgressDTO {
  static FlashProgressDTOFixtureFactory factory() =>
      FlashProgressDTOFixtureFactory();
}

class FlashProgressDTOFixtureFactory extends FixtureFactory<FlashProgressDTO> {
  @override
  FixtureDefinition<FlashProgressDTO> definition() => define(
        (faker, [int index = 0]) => FlashProgressDTO(
          phase: faker.randomGenerator.integer(3),
          bytesDone: faker.randomGenerator.integer(1000000, min: 1000),
          bytesTotal: faker.randomGenerator.integer(4000000000, min: 2000000),
          elapsedMs: faker.randomGenerator.integer(60000, min: 1000),
        ),
      );
}
