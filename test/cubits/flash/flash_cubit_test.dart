import 'dart:async';

import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/errors/repository_error.dart';
import 'package:fluoro/models/flash/create_flash.dart';
import 'package:fluoro/models/flash/delete_flash.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/repositories/flash_repository.dart';

import '../../fixtures/models/flash/create_flash_fixture_factory.dart';
import '../../fixtures/models/flash/flash_progress_fixture_factory.dart';
import 'flash_cubit_test.mocks.dart';

@GenerateMocks([
  FlashRepository,
])
void main() {
  late MockFlashRepository flashRepository;

  late FlashCubit cubit;

  late CreateFlash params;
  late FlashProgress first;
  late FlashProgress second;

  setUp(() {
    flashRepository = MockFlashRepository();

    cubit = FlashCubit(flashRepository: flashRepository);

    params = CreateFlashFixture.factory().makeSingle();
    first = FlashProgressFixture.factory().makeSingle();
    second = FlashProgressFixture.factory().makeSingle();
  });

  group('when the method create is called', () {
    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit emits FlashState.progressed for every progress, then FlashState.created',
      setUp: () {
        when(flashRepository.create(params))
            .thenAnswer((_) => Stream.fromIterable([first, second]));
      },
      build: () => cubit,
      act: (cubit) => cubit.create(params),
      expect: () => <FlashState>[
        FlashState.creating(params.drive),
        FlashState.progressed(params.drive, first),
        FlashState.progressed(params.drive, second),
        const FlashState.created(),
      ],
      verify: (_) {
        verify(flashRepository.create(params));
      },
    );

    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit emits FlashState.errorCreating with the LocalizedError, and never created',
      setUp: () {
        when(flashRepository.create(params)).thenAnswer(
          (_) => Stream<FlashProgress>.error(
            RepositoryError(FlashError(FlashErrorReason.writeFailed)),
          ),
        );
      },
      build: () => cubit,
      act: (cubit) => cubit.create(params),
      expect: () => <FlashState>[
        FlashState.creating(params.drive),
        FlashState.errorCreating(
          RepositoryError(FlashError(FlashErrorReason.writeFailed)),
        ),
      ],
      verify: (_) {
        verify(flashRepository.create(params));
      },
    );

    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit emits FlashState.errorCreating with a GenericError when the error is not localized',
      setUp: () {
        when(flashRepository.create(params))
            .thenAnswer((_) => Stream<FlashProgress>.error(StateError('boom')));
      },
      build: () => cubit,
      act: (cubit) => cubit.create(params),
      expect: () => <FlashState>[
        FlashState.creating(params.drive),
        FlashState.errorCreating(GenericError()),
      ],
      verify: (_) {
        verify(flashRepository.create(params));
      },
    );
  });

  group('when the method reset is called', () {
    late StreamController<FlashProgress> running;

    setUp(() {
      running = StreamController<FlashProgress>();
    });

    tearDown(() {
      running.close();
    });

    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit emits FlashState.initial and stops following the Flash',
      setUp: () {
        when(flashRepository.create(params)).thenAnswer((_) => running.stream);
      },
      build: () => cubit,
      act: (cubit) async {
        cubit.create(params);
        running.add(first);
        await Future<void>.delayed(Duration.zero);
        cubit.reset();
        running.add(second);
        await Future<void>.delayed(Duration.zero);
      },
      expect: () => <FlashState>[
        FlashState.creating(params.drive),
        FlashState.progressed(params.drive, first),
        const FlashState.initial(),
      ],
    );
  });

  group('when the method delete is called', () {
    late DeleteFlash deleteParams;
    late StreamController<FlashProgress> running;

    setUp(() {
      deleteParams = DeleteFlash(drive: params.drive);
      running = StreamController<FlashProgress>();
    });

    tearDown(() {
      running.close();
    });

    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit emits FlashState.deleting, then FlashState.deleted once the Flash reports it was cancelled',
      setUp: () {
        when(flashRepository.create(params)).thenAnswer((_) => running.stream);
        when(flashRepository.delete(deleteParams)).thenAnswer((_) async {});
      },
      build: () => cubit,
      act: (cubit) async {
        cubit.create(params);
        running.add(first);
        await Future<void>.delayed(Duration.zero);
        cubit.delete(deleteParams);
        await Future<void>.delayed(Duration.zero);
        running.add(second);
        running.addError(RepositoryError(FlashError(FlashErrorReason.cancelled)));
        await Future<void>.delayed(Duration.zero);
        await running.close();
        await Future<void>.delayed(Duration.zero);
      },
      expect: () => <FlashState>[
        FlashState.creating(params.drive),
        FlashState.progressed(params.drive, first),
        const FlashState.deleting(),
        const FlashState.deleted(),
      ],
      verify: (_) {
        verify(flashRepository.delete(deleteParams));
      },
    );

    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit emits FlashState.created when the Flash succeeded before it could be stopped',
      setUp: () {
        when(flashRepository.create(params)).thenAnswer((_) => running.stream);
        when(flashRepository.delete(deleteParams)).thenAnswer((_) async {});
      },
      build: () => cubit,
      act: (cubit) async {
        cubit.create(params);
        cubit.delete(deleteParams);
        await Future<void>.delayed(Duration.zero);
        await running.close();
        await Future<void>.delayed(Duration.zero);
      },
      expect: () => <FlashState>[
        FlashState.creating(params.drive),
        const FlashState.deleting(),
        const FlashState.created(),
      ],
      verify: (_) {
        verify(flashRepository.delete(deleteParams));
      },
    );

    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit emits FlashState.errorDeleting with the LocalizedError when the cancellation fails',
      setUp: () {
        when(flashRepository.create(params)).thenAnswer((_) => running.stream);
        when(flashRepository.delete(deleteParams)).thenAnswer(
          (_) async => throw RepositoryError(FlashError(FlashErrorReason.internal)),
        );
      },
      build: () => cubit,
      act: (cubit) async {
        cubit.create(params);
        cubit.delete(deleteParams);
        await Future<void>.delayed(Duration.zero);
      },
      expect: () => <FlashState>[
        FlashState.creating(params.drive),
        const FlashState.deleting(),
        FlashState.errorDeleting(
          params.drive,
          RepositoryError(FlashError(FlashErrorReason.internal)),
        ),
      ],
      verify: (_) {
        verify(flashRepository.delete(deleteParams));
      },
    );

    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit emits FlashState.errorDeleting with a GenericError when the error is not localized',
      setUp: () {
        when(flashRepository.create(params)).thenAnswer((_) => running.stream);
        when(flashRepository.delete(deleteParams))
            .thenAnswer((_) async => throw StateError('boom'));
      },
      build: () => cubit,
      act: (cubit) async {
        cubit.create(params);
        cubit.delete(deleteParams);
        await Future<void>.delayed(Duration.zero);
      },
      expect: () => <FlashState>[
        FlashState.creating(params.drive),
        const FlashState.deleting(),
        FlashState.errorDeleting(params.drive, GenericError()),
      ],
      verify: (_) {
        verify(flashRepository.delete(deleteParams));
      },
    );

    blocTest<FlashCubit, FlashState>(
      'test that FlashCubit ignores the call when no Flash runs',
      build: () => cubit,
      act: (cubit) => cubit.delete(deleteParams),
      expect: () => <FlashState>[],
      verify: (_) {
        verifyNever(flashRepository.delete(deleteParams));
      },
    );
  });
}
