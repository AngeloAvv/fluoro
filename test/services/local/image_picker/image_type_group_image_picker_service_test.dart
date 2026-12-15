import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/services/local/image/image_picker_service.dart';

void main() {
  group('imageTypeGroup', () {
    test('accepts plain and compressed Images', () {
      expect(
        ImagePickerServiceImpl.imageTypeGroup.extensions,
        containsAll(['iso', 'img', 'xz', 'gz', 'zst', 'bz2']),
      );
    });
  });
}
