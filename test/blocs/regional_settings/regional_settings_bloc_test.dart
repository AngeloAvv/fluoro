import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/blocs/regional_settings/regional_settings_bloc.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/models/regional_settings/get_regional_settings.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/repositories/regional_settings_repository.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';

import '../../fixtures/models/regional_settings/regional_settings_fixture_factory.dart';
import 'regional_settings_bloc_test.mocks.dart';

@GenerateMocks([
  RegionalSettingsRepository,
])
void main() {
  const params = GetRegionalSettings();

  late MockRegionalSettingsRepository repository;

  late RegionalSettingsBloc bloc;

  late RegionalSettings settings;
  late RepositoryError error;

  setUp(() {
    repository = MockRegionalSettingsRepository();

    bloc = RegionalSettingsBloc(regionalSettingsRepository: repository);

    settings = RegionalSettingsFixture.factory().makeSingle();
    error = RepositoryError(Error());
  });

  group('when the event GetRegionalSettingsEvent is added to the BLoC', () {
    blocTest<RegionalSettingsBloc, RegionalSettingsState>(
      'emits got with the regional settings of the Windows user',
      setUp: () {
        when(repository.get(params)).thenAnswer((_) async => settings);
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params),
      expect: () => [
        const RegionalSettingsState.getting(),
        RegionalSettingsState.got(settings),
      ],
      verify: (_) {
        verify(repository.get(params));
      },
    );

    blocTest<RegionalSettingsBloc, RegionalSettingsState>(
      'emits got with nothing when the host is not Windows',
      setUp: () {
        when(repository.get(params)).thenAnswer((_) async => null);
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params),
      expect: () => [
        const RegionalSettingsState.getting(),
        const RegionalSettingsState.got(null),
      ],
    );

    blocTest<RegionalSettingsBloc, RegionalSettingsState>(
      'emits errorGetting with the error of the repository',
      setUp: () {
        when(repository.get(params)).thenThrow(error);
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params),
      expect: () => [
        const RegionalSettingsState.getting(),
        RegionalSettingsState.errorGetting(error),
      ],
    );

    blocTest<RegionalSettingsBloc, RegionalSettingsState>(
      'emits errorGetting with a generic error for anything else',
      setUp: () {
        when(repository.get(params)).thenThrow(Exception());
      },
      build: () => bloc,
      act: (bloc) => bloc.get(params),
      expect: () => [
        const RegionalSettingsState.getting(),
        RegionalSettingsState.errorGetting(GenericError()),
      ],
    );
  });

  group('the settings of the state', () {
    test('are those read, and none until then or when none exist', () {
      expect(const RegionalSettingsState.initial().settings, isNull);
      expect(const RegionalSettingsState.getting().settings, isNull);
      expect(const RegionalSettingsState.got(null).settings, isNull);
      expect(RegionalSettingsState.got(settings).settings, settings);
      expect(RegionalSettingsState.errorGetting(error).settings, isNull);
    });
  });
}
