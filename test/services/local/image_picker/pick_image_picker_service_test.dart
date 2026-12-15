import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/misc/mappers/image_compression_mapper.dart';
import 'package:fluoro/misc/mappers/image_kind_mapper.dart';
import 'package:fluoro/misc/mappers/image_mapper.dart';
import 'package:fluoro/services/dto/image/picked_image_dto.dart';
import 'package:fluoro/services/local/image/image_picker_service.dart';
import 'package:talker/talker.dart';

import 'pick_image_picker_service_test.mocks.dart';

@GenerateMocks([
  FileSelectorPlatform,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockFileSelectorPlatform fileSelector;

  late ImagePickerService service;

  setUp(() {
    logger = MockTalker();
    fileSelector = MockFileSelectorPlatform();

    service = ImagePickerServiceImpl(
      fileSelector: fileSelector,
      imageMapper: const ImageMapperImpl(
        imageKindMapper: ImageKindMapperImpl(),
        imageCompressionMapper: ImageCompressionMapperImpl(),
      ),
      logger: logger,
    );
  });

  group('pick', () {
    late String path;

    setUp(() {
      path = '/${faker.lorem.word()}/${faker.lorem.word()}.iso';
    });

    test('returns the file the user chose', () async {
      when(
        fileSelector.openFile(
          acceptedTypeGroups: const [ImagePickerServiceImpl.imageTypeGroup],
        ),
      ).thenAnswer((_) async => XFile(path));

      final result = await service.pick();

      expect(result, PickedImageDTO(path: path));
      verify(
        fileSelector.openFile(
          acceptedTypeGroups: const [ImagePickerServiceImpl.imageTypeGroup],
        ),
      );
    });

    test('returns null when the dialog is dismissed', () async {
      when(
        fileSelector.openFile(
          acceptedTypeGroups: const [ImagePickerServiceImpl.imageTypeGroup],
        ),
      ).thenAnswer((_) async => null);

      final result = await service.pick();

      expect(result, isNull);
    });

    test('rethrows when the dialog fails', () async {
      final error = Exception();
      when(
        fileSelector.openFile(
          acceptedTypeGroups: const [ImagePickerServiceImpl.imageTypeGroup],
        ),
      ).thenThrow(error);

      try {
        await service.pick();
        fail('Should have thrown an exception');
      } catch (e) {
        expect(e, error);
      }
    });
  });
}
