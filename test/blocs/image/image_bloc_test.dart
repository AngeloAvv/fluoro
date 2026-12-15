import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/models/image/get_image.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/repositories/image_repository.dart';

import '../../fixtures/models/image/image_fixture_factory.dart';
import 'image_bloc_test.mocks.dart';

@GenerateMocks([
  ImageRepository,
])
void main() {
  late MockImageRepository imageRepository;

  late ImageBloc bloc;

  late Image image;

  setUp(() {
    imageRepository = MockImageRepository();

    bloc = ImageBloc(imageRepository: imageRepository);

    image = ImageFixture.factory().makeSingle();
  });

  group('when the event PickImageEvent is added to the BLoC', () {
    blocTest<ImageBloc, ImageState>(
      'test that ImageBloc emits ImageState.picked when the user picks an Image',
      setUp: () {
        when(imageRepository.pick()).thenAnswer((_) async => image);
      },
      build: () => bloc,
      act: (bloc) => bloc.pick(),
      expect: () => <ImageState>[
        const ImageState.picking(),
        ImageState.picked(image),
      ],
      verify: (_) {
        verify(imageRepository.pick());
      },
    );

    blocTest<ImageBloc, ImageState>(
      'test that ImageBloc emits ImageState.nonePicked when the dialog is dismissed',
      setUp: () {
        when(imageRepository.pick()).thenAnswer((_) async => null);
      },
      build: () => bloc,
      act: (bloc) => bloc.pick(),
      expect: () => <ImageState>[
        const ImageState.picking(),
        const ImageState.nonePicked(),
      ],
      verify: (_) {
        verify(imageRepository.pick());
      },
    );

    blocTest<ImageBloc, ImageState>(
      'test that ImageBloc emits ImageState.errorPicking when the repository throws a RepositoryError',
      setUp: () {
        when(imageRepository.pick()).thenThrow(RepositoryError(Error()));
      },
      build: () => bloc,
      act: (bloc) => bloc.pick(),
      expect: () => <ImageState>[
        const ImageState.picking(),
        ImageState.errorPicking(RepositoryError(Error())),
      ],
      verify: (_) {
        verify(imageRepository.pick());
      },
    );

    blocTest<ImageBloc, ImageState>(
      'test that ImageBloc emits ImageState.errorPicking with a GenericError when the repository throws',
      setUp: () {
        when(imageRepository.pick()).thenThrow(Error());
      },
      build: () => bloc,
      act: (bloc) => bloc.pick(),
      expect: () => <ImageState>[
        const ImageState.picking(),
        ImageState.errorPicking(GenericError()),
      ],
      verify: (_) {
        verify(imageRepository.pick());
      },
    );
  });

  group('when the event GetImageEvent is added to the BLoC', () {
    late GetImage params;

    setUp(() {
      params = GetImage(path: image.path);
    });

    blocTest<ImageBloc, ImageState>(
      'test that ImageBloc emits ImageState.got when the dropped Image is inspected',
      setUp: () {
        when(imageRepository.get(params)).thenAnswer((_) async => image);
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params.path),
      expect: () => <ImageState>[
        const ImageState.getting(),
        ImageState.got(image),
      ],
      verify: (_) {
        verify(imageRepository.get(params));
      },
    );

    blocTest<ImageBloc, ImageState>(
      'test that ImageBloc emits ImageState.errorGetting when the repository throws a RepositoryError',
      setUp: () {
        when(imageRepository.get(params)).thenThrow(RepositoryError(Error()));
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params.path),
      expect: () => <ImageState>[
        const ImageState.getting(),
        ImageState.errorGetting(RepositoryError(Error())),
      ],
      verify: (_) {
        verify(imageRepository.get(params));
      },
    );

    blocTest<ImageBloc, ImageState>(
      'test that ImageBloc emits ImageState.errorGetting with a GenericError when the repository throws',
      setUp: () {
        when(imageRepository.get(params)).thenThrow(Error());
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params.path),
      expect: () => <ImageState>[
        const ImageState.getting(),
        ImageState.errorGetting(GenericError()),
      ],
      verify: (_) {
        verify(imageRepository.get(params));
      },
    );
  });
}
