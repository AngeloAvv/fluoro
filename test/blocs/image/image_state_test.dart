import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../fixtures/models/image/image_fixture_factory.dart';

void main() {
  group('ImageStateImage', () {
    late Image image;

    setUp(() {
      image = ImageFixture.factory().makeSingle();
    });

    test('holds the Image once it is picked or got', () {
      expect(ImageState.picked(image).image, image);
      expect(ImageState.got(image).image, image);
    });

    test('holds none before one is chosen or when it failed', () {
      for (final state in [
        const ImageState.initial(),
        const ImageState.picking(),
        const ImageState.nonePicked(),
        const ImageState.getting(),
        ImageState.errorPicking(GenericError()),
        ImageState.errorGetting(GenericError()),
      ]) {
        expect(state.image, isNull);
      }
    });
  });
}
