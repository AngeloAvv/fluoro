import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:mockito/annotations.dart';
import 'package:mockito/mockito.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/misc/mappers/flash_mapper.dart';
import 'package:fluoro/misc/mappers/flash_phase_mapper.dart';
import 'package:fluoro/misc/mappers/partition_scheme_mapper.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/services/dto/flash/create_flash_dto.dart';
import 'package:fluoro/services/dto/flash/flash_progress_dto.dart';
import 'package:fluoro/services/dto/regional_settings/regional_settings_dto.dart';
import 'package:fluoro/services/local/ffi/native_regional_settings.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/local/ffi/native_flash_progress.dart';
import 'package:fluoro/services/local/ffi/native_flash_request.dart';
import 'package:fluoro/services/local/flash/flash_service.dart';
import 'package:talker/talker.dart';

import '../../../fixtures/services/local/ffi/native_flash_progress_fixture_factory.dart';
import 'create_flash_service_test.mocks.dart';

@GenerateMocks([
  FluoroLibrary,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {
  late MockTalker logger;
  late MockFluoroLibrary fluoroLibrary;

  late FlashService service;

  late CreateFlashDTO params;
  late NativeFlashProgress first;
  late NativeFlashProgress second;

  NativeFlashRequest requestOf(
    CreateFlashDTO dto, [
    NativeRegionalSettings? regionalSettings,
  ]) => NativeFlashRequest(
    imagePath: dto.imagePath,
    driveId: dto.driveId,
    verify: dto.verify,
    removeRequirements: dto.removeRequirements,
    removeOnlineAccount: dto.removeOnlineAccount,
    skipPrivacyQuestions: dto.skipPrivacyQuestions,
    disableBitLocker: dto.disableBitLocker,
    localAccountName: dto.localAccountName,
    regionalSettings: regionalSettings,
    partitionScheme: dto.partitionScheme,
    volumeLabel: dto.volumeLabel,
  );

  FlashProgressDTO dtoOf(NativeFlashProgress progress) => FlashProgressDTO(
        phase: progress.phase,
        bytesDone: progress.bytesDone,
        bytesTotal: progress.bytesTotal,
        elapsedMs: progress.elapsedMs,
      );

  setUp(() {
    logger = MockTalker();
    fluoroLibrary = MockFluoroLibrary();

    service = FlashServiceImpl(
      fluoroLibrary: fluoroLibrary,
      flashMapper: const FlashMapperImpl(
        flashPhaseMapper: FlashPhaseMapperImpl(),
        partitionSchemeMapper: PartitionSchemeMapperImpl(),
        regionalSettingsMapper: RegionalSettingsMapperImpl(),
      ),
      logger: logger,
    );

    params = const CreateFlashDTO(
      imagePath: '/home/me/a.iso',
      driveId: 'stick',
      verify: true,
      removeRequirements: true,
      removeOnlineAccount: false,
      skipPrivacyQuestions: true,
      disableBitLocker: false,
      localAccountName: 'Ada',
      partitionScheme: 1,
      volumeLabel: 'MY STICK',
    );
    first = NativeFlashProgressFixture.factory().makeSingle();
    second = NativeFlashProgressFixture.factory().makeSingle();
  });

  group('create', () {
    test('asks the native library to flash and maps every progress to a DTO',
        () async {
      when(fluoroLibrary.flash(requestOf(params)))
          .thenAnswer((_) => Stream.fromIterable([first, second]));

      final result = await service.create(params).toList();

      expect(result, [dtoOf(first), dtoOf(second)]);
      verify(fluoroLibrary.flash(requestOf(params)));
    });

    test('hands the regional settings to the native library as they are', () async {
      final withRegional = params.copyWith(
        regionalSettings: const RegionalSettingsDTO(
          language: 'it-IT',
          inputLocale: '0410:00000410',
          timeZone: 'W. Europe Standard Time',
        ),
      );
      const native = NativeRegionalSettings(
        language: 'it-IT',
        inputLocale: '0410:00000410',
        timeZone: 'W. Europe Standard Time',
      );
      when(fluoroLibrary.flash(requestOf(withRegional, native))).thenAnswer((_) => Stream.fromIterable([first]));

      final result = await service.create(withRegional).toList();

      expect(result, [dtoOf(first)]);
    });

    test('passes the failure of the Flash on', () async {
      final error = FlashError(FlashErrorReason.systemDrive);
      when(fluoroLibrary.flash(requestOf(params))).thenAnswer(
        (_) => Stream<NativeFlashProgress>.error(error),
      );

      await expectLater(service.create(params), emitsError(error));

    });

    test('cancelling the subscription cancels the native stream', () async {
      var cancelled = false;
      final controller = StreamController<NativeFlashProgress>(
        onCancel: () => cancelled = true,
      );
      when(fluoroLibrary.flash(requestOf(params)))
          .thenAnswer((_) => controller.stream);

      final subscription = service.create(params).listen((_) {});
      await pumpEventQueue();
      await subscription.cancel();
      await controller.close();

      expect(cancelled, isTrue);
    });
  });
}
