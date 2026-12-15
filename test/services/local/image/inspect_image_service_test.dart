import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/image_error.dart';
import 'package:fluoro/misc/mappers/image_compression_mapper.dart';
import 'package:fluoro/misc/mappers/image_kind_mapper.dart';
import 'package:fluoro/misc/mappers/image_mapper.dart';
import 'package:fluoro/services/dto/image/image_dto.dart';
import 'package:fluoro/services/dto/image/inspect_image_dto.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/local/ffi/native_image_info.dart';
import 'package:fluoro/services/local/image/image_service.dart';
import 'package:talker/talker.dart';

import '../../../fixtures/services/local/ffi/native_image_info_fixture_factory.dart';
import 'inspect_image_service_test.mocks.dart';

@GenerateMocks([
  FluoroLibrary,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockFluoroLibrary fluoroLibrary;

  late ImageService service;

  setUp(() {
    logger = MockTalker();
    fluoroLibrary = MockFluoroLibrary();

    service = ImageServiceImpl(
      fluoroLibrary: fluoroLibrary,
      imageMapper: const ImageMapperImpl(
        imageKindMapper: ImageKindMapperImpl(),
        imageCompressionMapper: ImageCompressionMapperImpl(),
      ),
      logger: logger,
    );
  });

  group('inspect', () {
    late NativeImageInfo info;
    late InspectImageDTO params;

    setUp(() {
      info = NativeImageInfoFixture.factory().makeSingle();
      params = InspectImageDTO(path: info.path);
    });

    test('maps the native info to an ImageDTO', () async {
      when(fluoroLibrary.inspectImage(params.path)).thenAnswer((_) async => info);

      final result = await service.inspect(params);

      expect(
        result,
        ImageDTO(
          path: info.path,
          kind: info.kind,
          sizeBytes: info.sizeBytes,
          volumeLabel: info.volumeLabel,
          installImagePath: info.installImagePath,
          installImageSizeBytes: info.installImageSizeBytes,
          compression: info.compression,
          sizeIsExact: info.sizeIsExact,
        ),
      );
      verify(fluoroLibrary.inspectImage(params.path));
    });

    test('rethrows what the native library throws', () async {
      final error = ImageError(ImageErrorReason.notAnImage);
      when(fluoroLibrary.inspectImage(params.path)).thenThrow(error);

      try {
        await service.inspect(params);
        fail('Should have thrown an exception');
      } catch (e) {
        expect(e, error);
      }

      verify(fluoroLibrary.inspectImage(params.path));
    });
  });
}
