import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/services/local/ffi/native_image_info.dart';

extension NativeImageInfoFixture on NativeImageInfo {
  static NativeImageInfoFixtureFactory factory() =>
      NativeImageInfoFixtureFactory();
}

class NativeImageInfoFixtureFactory extends FixtureFactory<NativeImageInfo> {
  @override
  FixtureDefinition<NativeImageInfo> definition() => define(
        (faker, [int index = 0]) => NativeImageInfo(
          path: '/${faker.lorem.word()}/${faker.lorem.word()}.iso',
          kind: faker.randomGenerator.integer(3),
          sizeBytes: faker.randomGenerator.integer(4000000000, min: 1),
          volumeLabel: faker.lorem.word(),
          installImagePath: null,
          installImageSizeBytes: 0,
          compression: 0,
          sizeIsExact: true,
        ),
      );
}
