import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/blocs/customization/customization_bloc.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/customization/edit_customization.dart';
import 'package:fluoro/models/customization/get_customization.dart';
import 'package:fluoro/repositories/customization_repository.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';

import '../../fixtures/models/customization/customization_fixture_factory.dart';
import 'customization_bloc_test.mocks.dart';

@GenerateMocks([
  CustomizationRepository,
])
void main() {
  late MockCustomizationRepository customizationRepository;

  late CustomizationBloc bloc;

  late Customization customization;
  late RepositoryError error;

  setUp(() {
    customizationRepository = MockCustomizationRepository();

    bloc = CustomizationBloc(
      customizationRepository: customizationRepository,
    );

    customization = CustomizationFixture.factory().makeSingle();
    error = RepositoryError(Error());
  });

  group('when the event GetCustomizationEvent is added to the BLoC', () {
    const params = GetCustomization();

    blocTest<CustomizationBloc, CustomizationState>(
      'emits got with the remembered Customization',
      setUp: () {
        when(customizationRepository.get(params))
            .thenAnswer((_) async => customization);
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params),
      expect: () => [
        const CustomizationState.getting(),
        CustomizationState.got(customization),
      ],
      verify: (_) {
        verify(customizationRepository.get(params));
      },
    );

    blocTest<CustomizationBloc, CustomizationState>(
      'emits errorGetting with the error of the repository',
      setUp: () {
        when(customizationRepository.get(params)).thenThrow(error);
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params),
      expect: () => [
        const CustomizationState.getting(),
        CustomizationState.errorGetting(error),
      ],
    );

    blocTest<CustomizationBloc, CustomizationState>(
      'emits errorGetting with a GenericError for anything else',
      setUp: () {
        when(customizationRepository.get(params)).thenThrow(Exception());
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params),
      expect: () => [
        const CustomizationState.getting(),
        CustomizationState.errorGetting(GenericError()),
      ],
    );
  });

  group('when the event EditCustomizationEvent is added to the BLoC', () {
    late EditCustomization params;

    setUp(() {
      params = EditCustomization(customization: customization);
    });

    blocTest<CustomizationBloc, CustomizationState>(
      'emits edited with the Customization the repository returns',
      setUp: () {
        when(customizationRepository.edit(params))
            .thenAnswer((_) async => customization);
      },
      build: () => bloc,
      act: (bloc) => bloc.edit(params),
      expect: () => [
        CustomizationState.editing(customization),
        CustomizationState.edited(customization),
      ],
      verify: (_) {
        verify(customizationRepository.edit(params));
      },
    );

    blocTest<CustomizationBloc, CustomizationState>(
      'reports the error of the repository and keeps what the user chose',
      setUp: () {
        when(customizationRepository.edit(params)).thenThrow(error);
      },
      build: () => bloc,
      act: (bloc) => bloc.edit(params),
      expect: () => [
        CustomizationState.editing(customization),
        CustomizationState.errorEditing(error),
        CustomizationState.edited(customization),
      ],
    );

    blocTest<CustomizationBloc, CustomizationState>(
      'reports a GenericError for anything else and keeps what the user chose',
      setUp: () {
        when(customizationRepository.edit(params)).thenThrow(Exception());
      },
      build: () => bloc,
      act: (bloc) => bloc.edit(params),
      expect: () => [
        CustomizationState.editing(customization),
        CustomizationState.errorEditing(GenericError()),
        CustomizationState.edited(customization),
      ],
    );
  });

  group('the customization of a state', () {
    test('is the first-run defaults until it is read', () {
      expect(
        const CustomizationState.initial().customization,
        const Customization(),
      );
      expect(
        const CustomizationState.getting().customization,
        const Customization(),
      );
    });

    test('is the one the state holds once it is known', () {
      for (final state in [
        CustomizationState.got(customization),
        CustomizationState.editing(customization),
        CustomizationState.edited(customization),
      ]) {
        expect(state.customization, customization);
      }
    });
  });
}
