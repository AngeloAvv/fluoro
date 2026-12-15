import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/models/flash/flash_phase.dart';
import 'package:fluoro/models/flash/flash_progress.dart';

extension FlashProgressFixture on FlashProgress {
  static FlashProgressFixtureFactory factory() => FlashProgressFixtureFactory();
}

class FlashProgressFixtureFactory extends FixtureFactory<FlashProgress> {
  @override
  FixtureDefinition<FlashProgress> definition() => define(
        (faker, [int index = 0]) => FlashProgress(
          phase: FlashPhase.writing,
          bytesDone: faker.randomGenerator.integer(1000000, min: 1000),
          bytesTotal: faker.randomGenerator.integer(4000000000, min: 2000000),
          elapsed: Duration(
            milliseconds: faker.randomGenerator.integer(60000, min: 1000),
          ),
        ),
      );
}
