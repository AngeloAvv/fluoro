import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/image_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/image_compression_mapper.dart';
import 'package:fluoro/misc/mappers/image_kind_mapper.dart';
import 'package:fluoro/misc/mappers/image_mapper.dart';
import 'package:fluoro/models/image/get_image.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/repositories/image_repository.dart';
import 'package:fluoro/services/dto/image/image_dto.dart';
import 'package:fluoro/services/dto/image/inspect_image_dto.dart';
import 'package:fluoro/services/local/image/image_picker_service.dart';
import 'package:fluoro/services/local/image/image_service.dart';
import 'package:talker/talker.dart';

import '../../fixtures/services/dto/image/image_dto_fixture_factory.dart';
import 'get_image_repository_test.mocks.dart';

@GenerateMocks([
  ImageService,
  ImagePickerService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockImageService imageService;
  late MockImagePickerService imagePickerService;

  late ImageRepository repository;

  late ImageDTO dto;
  late Image image;

  setUp(() {
    logger = MockTalker();
    imageService = MockImageService();
    imagePickerService = MockImagePickerService();

    repository = ImageRepositoryImpl(
      imageService: imageService,
      imagePickerService: imagePickerService,
      imageMapper: const ImageMapperImpl(
        imageKindMapper: ImageKindMapperImpl(),
        imageCompressionMapper: ImageCompressionMapperImpl(),
      ),
      logger: logger,
    );

    dto = ImageDTOFixture.factory().makeSingle().copyWith(kind: 2);
    image = Image(
      path: dto.path,
      kind: ImageKind.windowsInstaller,
      sizeBytes: dto.sizeBytes,
      volumeLabel: dto.volumeLabel,
      installImagePath: dto.installImagePath,
      installImageSizeBytes: dto.installImageSizeBytes,
    );
  });

  group('get', () {
    late GetImage params;

    setUp(() {
      params = GetImage(path: dto.path);
    });

    test('inspects the file and returns the Image', () async {
      when(imageService.inspect(InspectImageDTO(path: params.path)))
          .thenAnswer((_) async => dto);

      final result = await repository.get(params);

      expect(result, image);
      verify(imageService.inspect(InspectImageDTO(path: params.path)));
      verifyNever(imagePickerService.pick());
    });

    test('wraps the failure in a RepositoryError', () async {
      final error = ImageError(ImageErrorReason.unreadable);
      when(imageService.inspect(InspectImageDTO(path: params.path))).thenThrow(error);

      try {
        await repository.get(params);
        fail('Should have thrown an exception');
      } catch (e) {
        expect(e, RepositoryError(error));
      }

      verify(imageService.inspect(InspectImageDTO(path: params.path)));
    });
  });
}
