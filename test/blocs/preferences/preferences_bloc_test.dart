import 'package:bloc_test/bloc_test.dart';
import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/repositories/preferences_repository.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';

import 'preferences_bloc_test.mocks.dart';

@GenerateMocks([
  PreferencesRepository,
])
void main() {
  late MockPreferencesRepository preferencesRepository;

  late PreferencesBloc bloc;

  late ThemeMode theme;
  late bool value;
  late RepositoryError error;

  setUp(() {
    preferencesRepository = MockPreferencesRepository();

    bloc = PreferencesBloc(preferencesRepository: preferencesRepository);

    theme = faker.randomGenerator.element(ThemeMode.values);
    value = faker.randomGenerator.boolean();
    error = RepositoryError(Error());
  });

  group('when the event FetchPreferencesEvent is added to the BLoC', () {
    blocTest<PreferencesBloc, PreferencesState>(
      'emits fetched with the stored theme and choice',
      setUp: () {
        when(preferencesRepository.theme).thenAnswer((_) async => theme);
        when(preferencesRepository.verifyAfterFlash)
            .thenAnswer((_) async => value);
      },
      build: () => bloc,
      act: (bloc) => bloc.fetch(),
      expect: () => <PreferencesState>[
        const PreferencesState.fetching(),
        PreferencesState.fetched(theme: theme, verifyAfterFlash: value),
      ],
      verify: (_) {
        verify(preferencesRepository.theme);
        verify(preferencesRepository.verifyAfterFlash);
      },
    );

    blocTest<PreferencesBloc, PreferencesState>(
      'emits errorFetching with the error of the repository when the theme cannot be read',
      setUp: () {
        when(preferencesRepository.theme).thenThrow(error);
      },
      build: () => bloc,
      act: (bloc) => bloc.fetch(),
      expect: () => <PreferencesState>[
        const PreferencesState.fetching(),
        PreferencesState.errorFetching(error),
      ],
      verify: (_) {
        verify(preferencesRepository.theme);
      },
    );

    blocTest<PreferencesBloc, PreferencesState>(
      'emits errorFetching with the error of the repository when the choice cannot be read',
      setUp: () {
        when(preferencesRepository.theme).thenAnswer((_) async => theme);
        when(preferencesRepository.verifyAfterFlash).thenThrow(error);
      },
      build: () => bloc,
      act: (bloc) => bloc.fetch(),
      expect: () => <PreferencesState>[
        const PreferencesState.fetching(),
        PreferencesState.errorFetching(error),
      ],
      verify: (_) {
        verify(preferencesRepository.verifyAfterFlash);
      },
    );

    blocTest<PreferencesBloc, PreferencesState>(
      'emits errorFetching with a GenericError for anything else',
      setUp: () {
        when(preferencesRepository.theme).thenThrow(Exception());
      },
      build: () => bloc,
      act: (bloc) => bloc.fetch(),
      expect: () => <PreferencesState>[
        const PreferencesState.fetching(),
        PreferencesState.errorFetching(GenericError()),
      ],
      verify: (_) {
        verify(preferencesRepository.theme);
      },
    );
  });

  group('when the event SetThemePreferencesEvent is added to the BLoC', () {
    blocTest<PreferencesBloc, PreferencesState>(
      'stores the theme, then keeps the choice of the Verification',
      setUp: () {
        when(preferencesRepository.setTheme(theme)).thenAnswer((_) async {});
      },
      build: () => bloc,
      seed: () => PreferencesState.fetched(
        theme: ThemeMode.system,
        verifyAfterFlash: value,
      ),
      act: (bloc) => bloc.setTheme(theme),
      expect: () => <PreferencesState>[
        const PreferencesState.settingTheme(),
        PreferencesState.setTheme(theme),
        PreferencesState.fetched(theme: theme, verifyAfterFlash: value),
      ],
      verify: (_) {
        verify(preferencesRepository.setTheme(theme));
      },
    );

    blocTest<PreferencesBloc, PreferencesState>(
      'reports the error of the repository, then still shows the theme',
      setUp: () {
        when(preferencesRepository.setTheme(theme)).thenThrow(error);
      },
      build: () => bloc,
      seed: () => PreferencesState.fetched(
        theme: ThemeMode.system,
        verifyAfterFlash: value,
      ),
      act: (bloc) => bloc.setTheme(theme),
      expect: () => <PreferencesState>[
        const PreferencesState.settingTheme(),
        PreferencesState.errorSettingTheme(error),
        PreferencesState.fetched(theme: theme, verifyAfterFlash: value),
      ],
      verify: (_) {
        verify(preferencesRepository.setTheme(theme));
      },
    );

    blocTest<PreferencesBloc, PreferencesState>(
      'reports a GenericError for anything else, then still shows the theme',
      setUp: () {
        when(preferencesRepository.setTheme(theme)).thenThrow(Exception());
      },
      build: () => bloc,
      seed: () => PreferencesState.fetched(
        theme: ThemeMode.system,
        verifyAfterFlash: value,
      ),
      act: (bloc) => bloc.setTheme(theme),
      expect: () => <PreferencesState>[
        const PreferencesState.settingTheme(),
        PreferencesState.errorSettingTheme(GenericError()),
        PreferencesState.fetched(theme: theme, verifyAfterFlash: value),
      ],
      verify: (_) {
        verify(preferencesRepository.setTheme(theme));
      },
    );
  });

  group(
    'when the event SetVerifyAfterFlashPreferencesEvent is added to the BLoC',
    () {
      blocTest<PreferencesBloc, PreferencesState>(
        'stores the choice, then keeps the theme',
        setUp: () {
          when(preferencesRepository.setVerifyAfterFlash(value))
              .thenAnswer((_) async {});
        },
        build: () => bloc,
        seed: () => PreferencesState.fetched(
          theme: theme,
          verifyAfterFlash: !value,
        ),
        act: (bloc) => bloc.setVerifyAfterFlash(value),
        expect: () => <PreferencesState>[
          const PreferencesState.settingVerifyAfterFlash(),
          PreferencesState.fetched(theme: theme, verifyAfterFlash: value),
        ],
        verify: (_) {
          verify(preferencesRepository.setVerifyAfterFlash(value));
        },
      );

      blocTest<PreferencesBloc, PreferencesState>(
        'reports the failure, then still shows the choice',
        setUp: () {
          when(preferencesRepository.setVerifyAfterFlash(value))
              .thenThrow(error);
        },
        build: () => bloc,
        seed: () => PreferencesState.fetched(
          theme: theme,
          verifyAfterFlash: !value,
        ),
        act: (bloc) => bloc.setVerifyAfterFlash(value),
        expect: () => <PreferencesState>[
          const PreferencesState.settingVerifyAfterFlash(),
          PreferencesState.errorSettingVerifyAfterFlash(error),
          PreferencesState.fetched(theme: theme, verifyAfterFlash: value),
        ],
        verify: (_) {
          verify(preferencesRepository.setVerifyAfterFlash(value));
        },
      );

      blocTest<PreferencesBloc, PreferencesState>(
        'reports a GenericError for anything else, then still shows the choice',
        setUp: () {
          when(preferencesRepository.setVerifyAfterFlash(value))
              .thenThrow(Exception());
        },
        build: () => bloc,
        seed: () => PreferencesState.fetched(
          theme: theme,
          verifyAfterFlash: !value,
        ),
        act: (bloc) => bloc.setVerifyAfterFlash(value),
        expect: () => <PreferencesState>[
          const PreferencesState.settingVerifyAfterFlash(),
          PreferencesState.errorSettingVerifyAfterFlash(GenericError()),
          PreferencesState.fetched(theme: theme, verifyAfterFlash: value),
        ],
        verify: (_) {
          verify(preferencesRepository.setVerifyAfterFlash(value));
        },
      );

      blocTest<PreferencesBloc, PreferencesState>(
        'shows the choice with the theme of the system when the theme was never read',
        setUp: () {
          when(preferencesRepository.setVerifyAfterFlash(value))
              .thenAnswer((_) async {});
        },
        build: () => bloc,
        act: (bloc) => bloc.setVerifyAfterFlash(value),
        expect: () => <PreferencesState>[
          const PreferencesState.settingVerifyAfterFlash(),
          PreferencesState.fetched(
            theme: ThemeMode.system,
            verifyAfterFlash: value,
          ),
        ],
        verify: (_) {
          verify(preferencesRepository.setVerifyAfterFlash(value));
        },
      );
    },
  );
}
