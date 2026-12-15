import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/services/local/ffi/native_flash_progress.dart';

extension NativeFlashProgressFixture on NativeFlashProgress {
  static NativeFlashProgressFixtureFactory factory() =>
      NativeFlashProgressFixtureFactory();
}

class NativeFlashProgressFixtureFactory
    extends FixtureFactory<NativeFlashProgress> {
  @override
  FixtureDefinition<NativeFlashProgress> definition() => define(
        (faker, [int index = 0]) => NativeFlashProgress(
          phase: faker.randomGenerator.integer(3),
          bytesDone: faker.randomGenerator.integer(1000000, min: 1000),
          bytesTotal: faker.randomGenerator.integer(4000000000, min: 2000000),
          elapsedMs: faker.randomGenerator.integer(60000, min: 1000),
        ),
      );
}
