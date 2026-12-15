import 'dart:async';

import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/cubits/drive/drive_cubit.dart';
import 'package:fluoro/errors/drive_error.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/repositories/drive_repository.dart';

import '../../fixtures/models/drive/drive_fixture_factory.dart';
import 'drive_cubit_test.mocks.dart';

@GenerateMocks([
  DriveRepository,
])
void main() {
  late MockDriveRepository driveRepository;

  late DriveCubit cubit;

  late Drive drive;
  late Drive other;
  late StreamController<List<Drive>> firstStream;

  setUp(() {
    driveRepository = MockDriveRepository();

    cubit = DriveCubit(driveRepository: driveRepository);

    drive = DriveFixture.factory().makeSingle();
    other = DriveFixture.factory().makeSingle();
    firstStream = StreamController<List<Drive>>();
  });

  tearDown(() {
    firstStream.close();
  });

  group('when the method watch is called', () {
    blocTest<DriveCubit, DriveState>(
      'test that DriveCubit emits DriveState.watched with every list the repository streams',
      setUp: () {
        when(driveRepository.watch()).thenAnswer(
          (_) => Stream.fromIterable([
            [drive],
            [drive, other],
          ]),
        );
      },
      build: () => cubit,
      act: (cubit) => cubit.watch(),
      expect: () => <DriveState>[
        const DriveState.watching(),
        DriveState.watched([drive]),
        DriveState.watched([drive, other]),
      ],
      verify: (_) {
        verify(driveRepository.watch());
      },
    );

    blocTest<DriveCubit, DriveState>(
      'test that DriveCubit emits DriveState.empty when no Drive is connected',
      setUp: () {
        when(driveRepository.watch()).thenAnswer((_) => Stream.value([]));
      },
      build: () => cubit,
      act: (cubit) => cubit.watch(),
      expect: () => <DriveState>[
        const DriveState.watching(),
        const DriveState.empty(),
      ],
      verify: (_) {
        verify(driveRepository.watch());
      },
    );

    blocTest<DriveCubit, DriveState>(
      'test that DriveCubit emits DriveState.errorWatching when the repository streams a RepositoryError',
      setUp: () {
        when(driveRepository.watch()).thenAnswer(
          (_) => Stream.error(
            RepositoryError(DriveError(DriveErrorReason.unavailable)),
          ),
        );
      },
      build: () => cubit,
      act: (cubit) => cubit.watch(),
      expect: () => <DriveState>[
        const DriveState.watching(),
        DriveState.errorWatching(
          RepositoryError(DriveError(DriveErrorReason.unavailable)),
        ),
      ],
      verify: (_) {
        verify(driveRepository.watch());
      },
    );

    blocTest<DriveCubit, DriveState>(
      'test that DriveCubit emits DriveState.errorWatching with a GenericError when the stream fails with anything else',
      setUp: () {
        when(driveRepository.watch()).thenAnswer((_) => Stream.error(Error()));
      },
      build: () => cubit,
      act: (cubit) => cubit.watch(),
      expect: () => <DriveState>[
        const DriveState.watching(),
        DriveState.errorWatching(GenericError()),
      ],
      verify: (_) {
        verify(driveRepository.watch());
      },
    );

    blocTest<DriveCubit, DriveState>(
      'test that a new call replaces the previous subscription',
      setUp: () {
        var calls = 0;
        when(driveRepository.watch()).thenAnswer(
          (_) => calls++ == 0 ? firstStream.stream : Stream.value([other]),
        );
      },
      build: () => cubit,
      act: (cubit) {
        cubit.watch();
        cubit.watch();
        firstStream.add([drive]);
      },
      expect: () => <DriveState>[
        const DriveState.watching(),
        DriveState.watched([other]),
      ],
      verify: (_) {
        verify(driveRepository.watch()).called(2);
      },
    );
  });
}
