import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/image_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/misc/mappers/image_compression_mapper.dart';
import 'package:fluoro/misc/mappers/image_kind_mapper.dart';
import 'package:fluoro/misc/mappers/image_mapper.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_compression.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/repositories/image_repository.dart';
import 'package:fluoro/services/dto/image/image_dto.dart';
import 'package:fluoro/services/dto/image/inspect_image_dto.dart';
import 'package:fluoro/services/dto/image/picked_image_dto.dart';
import 'package:fluoro/services/local/image/image_picker_service.dart';
import 'package:fluoro/services/local/image/image_service.dart';
import 'package:talker/talker.dart';

import '../../fixtures/services/dto/image/image_dto_fixture_factory.dart';
import 'pick_image_repository_test.mocks.dart';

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

  group('pick', () {
    late PickedImageDTO picked;

    setUp(() {
      picked = PickedImageDTO(path: dto.path);
    });

    test('inspects the picked file and returns the Image', () async {
      when(imagePickerService.pick()).thenAnswer((_) async => picked);
      when(imageService.inspect(InspectImageDTO(path: picked.path)))
          .thenAnswer((_) async => dto);

      final result = await repository.pick();

      expect(result, image);
      verify(imagePickerService.pick());
      verify(imageService.inspect(InspectImageDTO(path: picked.path)));
    });

    test('maps a compressed Image of unrecorded size', () async {
      final compressed = dto.copyWith(compression: 3, sizeIsExact: false);
      when(imagePickerService.pick()).thenAnswer((_) async => picked);
      when(imageService.inspect(InspectImageDTO(path: picked.path)))
          .thenAnswer((_) async => compressed);

      final result = await repository.pick();

      expect(result?.compression, ImageCompression.zstd);
      expect(result?.sizeIsExact, isFalse);
      expect(result?.isCompressed, isTrue);
    });

    test('returns null and inspects nothing when the dialog is dismissed', () async {
      when(imagePickerService.pick()).thenAnswer((_) async => null);

      final result = await repository.pick();

      expect(result, isNull);
      verify(imagePickerService.pick());
      verifyNever(imageService.inspect(any));
    });

    test('wraps the failure in a RepositoryError', () async {
      final error = ImageError(ImageErrorReason.notAnImage);
      when(imagePickerService.pick()).thenAnswer((_) async => picked);
      when(imageService.inspect(InspectImageDTO(path: picked.path))).thenThrow(error);

      try {
        await repository.pick();
        fail('Should have thrown an exception');
      } catch (e) {
        expect(e, RepositoryError(error));
      }

      verify(imagePickerService.pick());
      verify(imageService.inspect(InspectImageDTO(path: picked.path)));
    });
  });
}
