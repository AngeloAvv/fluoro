import 'dart:async';

import 'package:bloc_test/bloc_test.dart';
import 'package:data_fixture_dart/data_fixture_dart.dart' hide Image;
import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:auto_route/auto_route.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/cubits/drive/drive_cubit.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/blocs/customization/customization_bloc.dart';
import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluoro/blocs/regional_settings/regional_settings_bloc.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/models/customization/edit_customization.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/flash/create_flash.dart';
import 'package:fluoro/models/flash/delete_flash.dart';
import 'package:fluoro/models/flash/flash_phase.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/pages/main/widgets/buttons/flash_button.dart';
import 'package:fluoro/errors/drive_error.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/errors/image_error.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/drive_column.dart';
import 'package:fluoro/pages/main/widgets/drive_tile.dart';
import 'package:fluoro/pages/main/widgets/image_summary.dart';
import 'package:fluoro/pages/main/widgets/step_indicator.dart';
import 'package:mocktail/mocktail.dart';

import '../../fixtures/models/drive/drive_fixture_factory.dart';
import '../../fixtures/models/flash/create_flash_fixture_factory.dart';
import '../../fixtures/models/flash/delete_flash_fixture_factory.dart';
import '../../fixtures/models/image/image_fixture_factory.dart';
import '../../utils/main_test_router.dart';
import '../../utils/utils.dart';

void main() {
  const gib = 1024 * 1024 * 1024;

  late MockImageBloc bloc;
  late MockDriveCubit driveCubit;
  late MockFlashCubit flashCubit;
  late MockPreferencesBloc preferencesBloc;
  late MockCustomizationBloc customizationBloc;
  late MockRegionalSettingsBloc regionalSettingsBloc;

  late Image image;

  late List<PageRouteInfo> defaultSteps;

  setUpAll(() {
    registerFallbackValue(CreateFlashFixture.factory().makeSingle());
    registerFallbackValue(DeleteFlashFixture.factory().makeSingle());
    registerFallbackValue(ImageFixture.factory().makeSingle());
    registerFallbackValue(
      const EditCustomization(customization: Customization()),
    );

  });

  setUp(() {
    bloc = MockImageBloc();
    driveCubit = MockDriveCubit();
    flashCubit = MockFlashCubit();
    preferencesBloc = MockPreferencesBloc();
    customizationBloc = MockCustomizationBloc();
    regionalSettingsBloc = MockRegionalSettingsBloc();
    defaultSteps = const [ImageRoute()];
    whenListen(
      regionalSettingsBloc,
      const Stream<RegionalSettingsState>.empty(),
      initialState: const RegionalSettingsState.got(null),
    );
    whenListen(
      customizationBloc,
      const Stream<CustomizationState>.empty(),
      initialState: const CustomizationState.got(Customization()),
    );
    whenListen(
      preferencesBloc,
      const Stream<PreferencesState>.empty(),
      initialState: const PreferencesState.fetched(
        theme: ThemeMode.system,
        verifyAfterFlash: true,
      ),
    );
    whenListen(
      flashCubit,
      const Stream<FlashState>.empty(),
      initialState: const FlashState.initial(),
    );

    image = ImageFixture.factory().makeSingle().copyWith(
          path: '/home/me/${faker.lorem.word()}.iso',
          kind: ImageKind.hybridLinux,
        );
  });

  Future<void> pumpPage(
    WidgetTester tester,
    ImageState state, {
    DriveState driveState = const DriveState.empty(),
    bool settle = true,
    Stream<ImageState> imageStates = const Stream<ImageState>.empty(),
    FlashState? step,
    List<PageRouteInfo>? steps,
  }) async {
    if (step != null) {
      whenListen(
        flashCubit,
        const Stream<FlashState>.empty(),
        initialState: step,
      );
    }
    whenListen(bloc, imageStates, initialState: state);
    whenListen(
      driveCubit,
      const Stream<DriveState>.empty(),
      initialState: driveState,
    );

    await tester.pumpWidget(
      MultiBlocProvider(
        providers: [
          BlocProvider<ImageBloc>.value(value: bloc),
          BlocProvider<DriveCubit>.value(value: driveCubit),
          BlocProvider<FlashCubit>.value(value: flashCubit),
          BlocProvider<PreferencesBloc>.value(value: preferencesBloc),
          BlocProvider<CustomizationBloc>.value(value: customizationBloc),
          BlocProvider<RegionalSettingsBloc>.value(
            value: regionalSettingsBloc,
          ),
        ],
        child: TestApp(
          localizationsEnabled: true,
          router: MainTestRouter(),
          initialRoutes: [MainTestRoute(children: steps ?? defaultSteps)],
        ),
      ),
    );
    if (settle) {
      await tester.pumpAndSettle();
    } else {
      for (var frame = 0; frame < 3; frame++) {
        await tester.pump(const Duration(milliseconds: 100));
      }
    }
  }

  List<String> activeSteps(WidgetTester tester) => tester
      .widgetList<StepIndicator>(find.byType(StepIndicator))
      .where((step) => step.active)
      .map((step) => step.label)
      .toList(growable: false);

  group('MainPage', () {
    testWidgets('invites the user to pick an Image at first', (tester) async {
      await pumpPage(tester, const ImageState.initial());

      expect(findSemantics(imageEmptyView), findsOneWidget);
      expect(find.byType(StepIndicator), findsNWidgets(3));
    });

    testWidgets('asks the bloc to pick an Image when Select Image is tapped',
        (tester) async {
      await pumpPage(tester, const ImageState.initial());

      await tester.tap(find.text('Select Image'));
      await tester.pumpAndSettle();

      verify(() => bloc.pick()).called(1);
    });

    testWidgets('shows a progress ring while the Image is read', (tester) async {
      await pumpPage(tester, const ImageState.getting(), settle: false);

      expect(find.byType(ProgressRing), findsOneWidget);
    });

    testWidgets('shows the picked Image with its name, size and kind',
        (tester) async {
      await pumpPage(tester, ImageState.picked(image));

      expect(find.byType(ImageSummary), findsOneWidget);
      expect(find.text(image.name), findsOneWidget);
      expect(find.text('Size: ${image.formattedSize}'), findsOneWidget);
      expect(find.text('Kind: Linux'), findsOneWidget);
    });

    testWidgets('shows a dropped Image the same way', (tester) async {
      await pumpPage(tester, ImageState.got(image));

      expect(find.byType(ImageSummary), findsOneWidget);
    });

    testWidgets('lets the user replace the Image', (tester) async {
      await pumpPage(tester, ImageState.picked(image));

      await tester.tap(find.text('Change Image'));
      await tester.pumpAndSettle();

      verify(() => bloc.pick()).called(1);
    });

    testWidgets('adds the Customization step for a Windows installer',
        (tester) async {
      await pumpPage(
        tester,
        ImageState.got(image.copyWith(kind: ImageKind.windowsInstaller)),
      );

      expect(find.byType(StepIndicator), findsNWidgets(4));
    });

    group('Step flow', () {
      late Image windows;
      late Image linux;
      late Drive usbStick;

      setUp(() {
        windows = image.copyWith(
          kind: ImageKind.windowsInstaller,
          sizeBytes: 4 * gib,
        );
        linux = image.copyWith(kind: ImageKind.hybridLinux, sizeBytes: 4 * gib);
        usbStick = DriveFixture.factory().makeSingle().copyWith(
          name: 'Kingston Stick',
          sizeBytes: 64 * gib,
        );
      });

      testWidgets('starts on the Image step', (tester) async {
        await pumpPage(tester, const ImageState.initial());

        expect(activeSteps(tester), ['Image']);
        expect(findSemantics(imageEmptyView), findsOneWidget);
      });

      testWidgets('moves on once an Image is picked', (tester) async {
        final images = StreamController<ImageState>();
        await pumpPage(
          tester,
          const ImageState.initial(),
          imageStates: images.stream,
        );

        images.add(ImageState.picked(windows));
        await tester.pumpAndSettle();
        unawaited(images.close());

        expect(activeSteps(tester), ['Customization']);
      });

      testWidgets('moves on once an Image is dropped', (tester) async {
        final images = StreamController<ImageState>();
        await pumpPage(
          tester,
          const ImageState.initial(),
          imageStates: images.stream,
        );

        images.add(ImageState.got(linux));
        await tester.pumpAndSettle();
        unawaited(images.close());

        expect(activeSteps(tester), ['Drive']);
      });

      testWidgets('does not move on when the Image changes past the Image step', (
        tester,
      ) async {
        final images = StreamController<ImageState>();
        await pumpPage(
          tester,
          ImageState.picked(windows),
          imageStates: images.stream,
          steps: const [ImageRoute(), DriveRoute()],
        );

        images.add(ImageState.got(linux));
        await tester.pumpAndSettle();
        unawaited(images.close());

        expect(activeSteps(tester), ['Drive']);
        expect(find.byType(DriveColumn), findsOneWidget);
      });

      testWidgets('shows a revisited Image step with Change Image and Next', (
        tester,
      ) async {
        await pumpPage(tester, ImageState.picked(windows));

        expect(activeSteps(tester), ['Image']);
        expect(find.text(windows.name), findsOneWidget);
        expect(find.text('Change Image'), findsOneWidget);
        expect(find.text('Back'), findsNothing);
        expect(findSemantics(customizationStep), findsNothing);
        expect(findSemantics(driveList), findsNothing);

        await tester.tap(find.text('Next'));
        await tester.pumpAndSettle();

        expect(activeSteps(tester), ['Customization']);
      });

      group('Customization step', () {
        Future<void> pumpCustomization(WidgetTester tester) => pumpPage(
          tester,
          ImageState.picked(windows),
          driveState: DriveState.watched([usbStick]),
          steps: const [ImageRoute(), CustomizationRoute()],
        );

        testWidgets('shows only the Image and the Customization', (tester) async {
          await pumpCustomization(tester);

          expect(activeSteps(tester), ['Customization']);
          expect(find.text(windows.name), findsOneWidget);
          expect(findSemantics(customizationStep), findsOneWidget);
          expect(find.text('Change Image'), findsNothing);
          expect(find.text('Kingston Stick'), findsNothing);
          expect(find.byType(FlashButton), findsNothing);
        });

        testWidgets('goes back to the Image step', (tester) async {
          await pumpCustomization(tester);

          await tester.ensureVisible(find.text('Back'));
          await tester.tap(find.text('Back'));
          await tester.pumpAndSettle();

          expect(activeSteps(tester), ['Image']);
        });

        testWidgets('goes on to the Drive step', (tester) async {
          await pumpCustomization(tester);

          await tester.ensureVisible(find.text('Next'));
          await tester.tap(find.text('Next'));
          await tester.pumpAndSettle();

          expect(activeSteps(tester), ['Drive']);
        });

        testWidgets('cannot go on while the Customization is invalid', (
          tester,
        ) async {
          whenListen(
            customizationBloc,
            const Stream<CustomizationState>.empty(),
            initialState: const CustomizationState.got(
              Customization(createLocalAccount: true),
            ),
          );
          await pumpCustomization(tester);

          expect(
            tester.widget<FilledButton>(find.byType(FilledButton)).onPressed,
            isNull,
          );
          await tester.tap(find.text('Next'), warnIfMissed: false);
          await tester.pumpAndSettle();

          expect(activeSteps(tester), ['Customization']);
        });
      });

      group('Drive step', () {
        testWidgets('shows the Drives, the Image and a recap of the Customization', (
          tester,
        ) async {
          whenListen(
            customizationBloc,
            const Stream<CustomizationState>.empty(),
            initialState: const CustomizationState.got(
              Customization(disableBitLocker: true),
            ),
          );
          await pumpPage(
            tester,
            ImageState.picked(windows),
            driveState: DriveState.watched([usbStick]),
            steps: const [ImageRoute(), DriveRoute()],
          );

          expect(activeSteps(tester), ['Drive']);
          expect(find.text(windows.name), findsOneWidget);
          expect(find.text('Kingston Stick'), findsOneWidget);
          expect(findSemantics(customizationRecap), findsOneWidget);
          expect(find.textContaining('BitLocker'), findsOneWidget);
          expect(findSemantics(customizationStep), findsNothing);
          expect(find.byType(Checkbox), findsNothing);
          expect(find.text('Change Image'), findsNothing);
        });

        testWidgets('goes back to the Customization step', (tester) async {
          await pumpPage(
            tester,
            ImageState.picked(windows),
            driveState: DriveState.watched([usbStick]),
            steps: const [
              ImageRoute(),
              CustomizationRoute(),
              DriveRoute(),
            ],
          );

          await tester.ensureVisible(find.text('Back'));
          await tester.tap(find.text('Back'));
          await tester.pumpAndSettle();

          expect(activeSteps(tester), ['Customization']);
        });

        testWidgets('has no Customization to recap for a Linux Image', (
          tester,
        ) async {
          await pumpPage(
            tester,
            ImageState.picked(linux),
            driveState: DriveState.watched([usbStick]),
            steps: const [ImageRoute(), DriveRoute()],
          );

          expect(find.byType(StepIndicator), findsNWidgets(3));
          expect(findSemantics(customizationRecap), findsNothing);
          expect(find.text('Kingston Stick'), findsOneWidget);

          await tester.tap(find.text('Back'));
          await tester.pumpAndSettle();

          expect(activeSteps(tester), ['Image']);
        });
      });
    });

    group('Customization', () {
      late Image windows;
      late Drive usbStick;

      setUp(() {
        image = image.copyWith(sizeBytes: 4 * gib);
        windows = image.copyWith(kind: ImageKind.windowsInstaller);
        usbStick = DriveFixture.factory().makeSingle().copyWith(
          name: 'Kingston Stick',
          sizeBytes: 64 * gib,
        );
      });

      Future<void> flashOnto(WidgetTester tester) async {
        await tester.tap(find.text('Kingston Stick'));
        await tester.pumpAndSettle();
        await tester.tap(
          find.descendant(
            of: find.byType(FlashButton),
            matching: find.text('Flash'),
          ),
        );
        await tester.pumpAndSettle();
        await tester.tap(find.text('Erase and Flash'));
        await tester.pumpAndSettle();
      }

      testWidgets('appears for a Windows installer with what was remembered', (
        tester,
      ) async {
        await pumpPage(tester, ImageState.picked(windows),
          steps: const [ImageRoute(), CustomizationRoute()],
        );

        expect(findSemantics(customizationStep), findsOneWidget);
        final boxes = tester.widgetList<Checkbox>(find.byType(Checkbox));
        expect(boxes.map((box) => box.checked), [
          true,
          true,
          true,
          false,
          false,
        ]);
      });

      testWidgets('does not exist for any other Image', (tester) async {
        await pumpPage(tester, ImageState.picked(image),
          steps: const [ImageRoute(), DriveRoute()],
        );

        expect(findSemantics(customizationStep), findsNothing);
        expect(find.byType(StepIndicator), findsNWidgets(3));
      });

      testWidgets('asks the cubit to remember a change', (tester) async {
        when(
          () => customizationBloc.edit(
            const EditCustomization(
              customization: Customization(removeOnlineAccount: false),
            ),
          ),
        ).thenAnswer((_) async {});
        await pumpPage(tester, ImageState.picked(windows),
          steps: const [ImageRoute(), CustomizationRoute()],
        );
        final onlineAccount = find.text(
          'Remove the online Microsoft account requirement',
        );
        await tester.ensureVisible(onlineAccount);
        await tester.tap(onlineAccount);
        await tester.pumpAndSettle();

        verify(
          () => customizationBloc.edit(
            const EditCustomization(
              customization: Customization(removeOnlineAccount: false),
            ),
          ),
        ).called(1);
      });

      testWidgets('is handed to the Flash of a Windows installer', (
        tester,
      ) async {
        const remembered = Customization(
          removeOnlineAccount: false,
          disableBitLocker: true,
          createLocalAccount: true,
          localAccountName: 'Ada',
        );
        whenListen(
          customizationBloc,
          const Stream<CustomizationState>.empty(),
          initialState: const CustomizationState.got(remembered),
        );
        await pumpPage(
          tester,
          ImageState.picked(windows),
          driveState: DriveState.watched([usbStick]),
          steps: const [ImageRoute(), DriveRoute()],
        );

        await flashOnto(tester);

        verify(
          () => flashCubit.create(
            CreateFlash(
              image: windows,
              drive: usbStick,
              verify: false,
              customization: remembered,
              volumeLabel: windows.suggestedVolumeLabel.value,
            ),
          ),
        ).called(1);
      });

      testWidgets('cannot be flashed with an invalid local account name', (
        tester,
      ) async {
        whenListen(
          customizationBloc,
          const Stream<CustomizationState>.empty(),
          initialState: const CustomizationState.got(
            Customization(createLocalAccount: true, localAccountName: 'a/b'),
          ),
        );
        await pumpPage(
          tester,
          ImageState.picked(windows),
          driveState: DriveState.watched([usbStick]),
          steps: const [ImageRoute(), DriveRoute()],
        );
        await tester.tap(find.text('Kingston Stick'));
        await tester.pumpAndSettle();

        expect(
          tester.widget<FlashButton>(find.byType(FlashButton)).onPressed,
          isNull,
        );
      });

      group('regional settings', () {
        const italian = RegionalSettings(
          language: 'it-IT',
          inputLocale: '0410:00000410',
          timeZone: 'W. Europe Standard Time',
        );

        void windowsHost() => whenListen(
          regionalSettingsBloc,
          const Stream<RegionalSettingsState>.empty(),
          initialState: const RegionalSettingsState.got(italian),
        );

        testWidgets('are not offered on a host that is not Windows', (
          tester,
        ) async {
          await pumpPage(tester, ImageState.picked(windows),
          steps: const [ImageRoute(), CustomizationRoute()],
        );

          expect(findSemantics(applyRegionalSettingsCheckbox), findsNothing);
        });

        testWidgets('are offered on a Windows host, with the values read', (
          tester,
        ) async {
          windowsHost();
          await pumpPage(tester, ImageState.picked(windows),
          steps: const [ImageRoute(), CustomizationRoute()],
        );

          expect(findSemantics(applyRegionalSettingsCheckbox), findsOneWidget);
          expect(find.textContaining('it-IT'), findsOneWidget);
          expect(find.textContaining('W. Europe Standard Time'), findsOneWidget);
        });

        testWidgets('are handed to the Flash when the option is on', (
          tester,
        ) async {
          windowsHost();
          const chosen = Customization(applyRegionalSettings: true);
          whenListen(
            customizationBloc,
            const Stream<CustomizationState>.empty(),
            initialState: const CustomizationState.got(chosen),
          );
          await pumpPage(
            tester,
            ImageState.picked(windows),
            driveState: DriveState.watched([usbStick]),
          steps: const [ImageRoute(), DriveRoute()],
        );

          await flashOnto(tester);

          verify(
            () => flashCubit.create(
              CreateFlash(
                image: windows,
                drive: usbStick,
                verify: false,
                customization: chosen,
                regionalSettings: italian,
                volumeLabel: windows.suggestedVolumeLabel.value,
              ),
            ),
          ).called(1);
        });

        testWidgets('are not handed to the Flash when the option is off', (
          tester,
        ) async {
          windowsHost();
          await pumpPage(
            tester,
            ImageState.picked(windows),
            driveState: DriveState.watched([usbStick]),
          steps: const [ImageRoute(), DriveRoute()],
        );

          await flashOnto(tester);

          verify(
            () => flashCubit.create(
              CreateFlash(
                image: windows,
                drive: usbStick,
                verify: false,
                customization: const Customization(),
                volumeLabel: windows.suggestedVolumeLabel.value,
              ),
            ),
          ).called(1);
        });

        testWidgets('are not handed to the Flash on a host that is not Windows '
            'even if the option was remembered', (tester) async {
          const chosen = Customization(applyRegionalSettings: true);
          whenListen(
            customizationBloc,
            const Stream<CustomizationState>.empty(),
            initialState: const CustomizationState.got(chosen),
          );
          await pumpPage(
            tester,
            ImageState.picked(windows),
            driveState: DriveState.watched([usbStick]),
          steps: const [ImageRoute(), DriveRoute()],
        );

          await flashOnto(tester);

          verify(
            () => flashCubit.create(
              CreateFlash(
                image: windows,
                drive: usbStick,
                verify: false,
                customization: chosen,
                volumeLabel: windows.suggestedVolumeLabel.value,
              ),
            ),
          ).called(1);
        });

        testWidgets('ask the cubit to remember the choice', (tester) async {
          windowsHost();
          when(
            () => customizationBloc.edit(
              const EditCustomization(
                customization: Customization(applyRegionalSettings: true),
              ),
            ),
          ).thenAnswer((_) async {});
          await pumpPage(tester, ImageState.picked(windows),
          steps: const [ImageRoute(), CustomizationRoute()],
        );

          await tester.ensureVisible(
            find.text('Use my Windows regional settings'),
          );
          await tester.tap(
            find.text('Use my Windows regional settings'),
          );
          await tester.pumpAndSettle();

          verify(
            () => customizationBloc.edit(
              const EditCustomization(
                customization: Customization(applyRegionalSettings: true),
              ),
            ),
          ).called(1);
        });
      });

      testWidgets('is not handed to the Flash of any other Image', (
        tester,
      ) async {
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([usbStick]),
          steps: const [ImageRoute(), DriveRoute()],
        );

        await flashOnto(tester);

        verify(
          () => flashCubit.create(
            CreateFlash(
              image: image,
              drive: usbStick,
              verify: true,
              customization: const Customization().stock,
            ),
          ),
        ).called(1);
      });
    });

    testWidgets('shows a clear error when the file is not an Image',
        (tester) async {
      await pumpPage(
        tester,
        ImageState.errorGetting(ImageError(ImageErrorReason.notAnImage)),
      );

      expect(findSemantics(imageErrorView), findsOneWidget);
      expect(find.text('This file is not a disk image.'), findsOneWidget);
    });

    testWidgets('lets the user pick again after an error', (tester) async {
      await pumpPage(
        tester,
        ImageState.errorPicking(ImageError(ImageErrorReason.unreadable)),
      );

      await tester.tap(find.text('Select Image'));
      await tester.pumpAndSettle();

      verify(() => bloc.pick()).called(1);
    });

    group('Drive step', () {
      late Drive stick;

      setUp(() {
        defaultSteps = const [ImageRoute(), DriveRoute()];
        image = image.copyWith(sizeBytes: 4 * gib);
        stick = DriveFixture.factory().makeSingle().copyWith(sizeBytes: 16 * gib);
      });

      testWidgets('is not shown before an Image is chosen', (tester) async {
        await pumpPage(tester, const ImageState.initial());

        expect(findSemantics(driveStep), findsNothing);
      });

      testWidgets('shows the Drives next to the chosen Image', (tester) async {
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick]),
        );

        expect(findSemantics(driveStep), findsOneWidget);
        expect(find.byType(DriveTile), findsOneWidget);
        expect(find.text(stick.name), findsOneWidget);
      });

      testWidgets('makes the Drive step the active one', (tester) async {
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick]),
        );

        final active = tester
            .widgetList<StepIndicator>(find.byType(StepIndicator))
            .where((step) => step.active)
            .map((step) => step.label);

        expect(active, ['Drive']);
      });

      testWidgets('shows a progress ring while the Drives are listed',
          (tester) async {
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: const DriveState.watching(),
          settle: false,
        );

        expect(find.byType(ProgressRing), findsOneWidget);
      });

      testWidgets('lets the user try again when the Drives cannot be listed',
          (tester) async {
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.errorWatching(
            DriveError(DriveErrorReason.unavailable),
          ),
        );

        await tester.tap(find.text('Try again'));
        await tester.pumpAndSettle();

        verify(() => driveCubit.watch()).called(1);
      });

      testWidgets('lets the user choose exactly one Drive', (tester) async {
        final other = DriveFixture.factory()
            .makeSingle()
            .copyWith(sizeBytes: 32 * gib, name: 'Other stick');
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick.copyWith(name: 'First stick'), other]),
        );

        await tester.tap(find.text('First stick'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('Other stick'));
        await tester.pumpAndSettle();

        final selected = tester
            .widgetList<ListTile>(find.byType(ListTile))
            .where((tile) => tile.selected);
        expect(selected, hasLength(1));
      });

      testWidgets('warns when the chosen Drive is larger than 128 GB',
          (tester) async {
        final large = stick.copyWith(name: 'Huge disk', sizeBytes: 256 * gib);
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([large]),
        );
        expect(findSemantics(largeDriveWarning), findsNothing);

        await tester.tap(find.text('Huge disk'));
        await tester.pumpAndSettle();

        expect(findSemantics(largeDriveWarning), findsOneWidget);
      });

      testWidgets('reveals internal disks only with Show all drives',
          (tester) async {
        final internal = stick.copyWith(
          name: 'Internal NVMe',
          removable: false,
          usb: false,
          sizeBytes: 512 * gib,
        );
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick, internal]),
        );
        expect(find.text('Internal NVMe'), findsNothing);

        await tester.tap(find.text('Advanced'));
        await tester.pumpAndSettle();
        await tester.tap(find.byType(ToggleSwitch));
        await tester.pumpAndSettle();

        expect(find.text('Internal NVMe'), findsOneWidget);
      });
    });

    group('Flash', () {
      late Drive stick;

      setUp(() {
        defaultSteps = const [ImageRoute(), DriveRoute()];
        image = image.copyWith(sizeBytes: 4 * gib);
        stick = DriveFixture.factory()
            .makeSingle()
            .copyWith(sizeBytes: 16 * gib, name: 'Kingston Stick');
      });

      Future<void> pumpFlashState(WidgetTester tester, FlashState flashState) async {
        whenListen(
          flashCubit,
          const Stream<FlashState>.empty(),
          initialState: flashState,
        );
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick]),
          steps: const [ImageRoute(), DriveRoute(), FlashRoute()],
          settle: flashState is! CreatingFlashState &&
              flashState is! DeletingFlashState,
        );
      }

      Future<void> settleRunning(WidgetTester tester) async {
        await tester.pump();
        await tester.pump(const Duration(milliseconds: 500));
      }

      final flashLabel = find.descendant(
        of: find.byType(FlashButton),
        matching: find.text('Flash'),
      );

      bool flashEnabled(WidgetTester tester) =>
          tester.widget<FlashButton>(find.byType(FlashButton)).onPressed != null;

      testWidgets('offers the Flash button, enabled once a Drive is chosen',
          (tester) async {
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick]),
        );
        expect(findSemantics(flashButton), findsOneWidget);
        expect(flashEnabled(tester), isFalse);

        await tester.tap(find.text('Kingston Stick'));
        await tester.pumpAndSettle();

        expect(flashEnabled(tester), isTrue);
      });

      testWidgets('asks before erasing, and starts nothing when cancelled',
          (tester) async {
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick]),
        );
        await tester.tap(find.text('Kingston Stick'));
        await tester.pumpAndSettle();

        await tester.tap(flashLabel);
        await tester.pumpAndSettle();
        expect(findSemantics(flashConfirmationDialog), findsOneWidget);
        verifyNever(() => flashCubit.create(any()));

        await tester.tap(find.text('Cancel'));
        await tester.pumpAndSettle();

        verifyNever(() => flashCubit.create(any()));
      });

      testWidgets('starts the Flash of the Image onto the Drive once confirmed',
          (tester) async {
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick]),
        );
        await tester.tap(find.text('Kingston Stick'));
        await tester.pumpAndSettle();

        await tester.tap(flashLabel);
        await tester.pumpAndSettle();
        await tester.tap(find.text('Erase and Flash'));
        await tester.pumpAndSettle();

        verify(
          () => flashCubit.create(
              CreateFlash(
                image: image,
                drive: stick,
                verify: true,
                customization: const Customization().stock,
              ),
            ),
        ).called(1);
      });

      group('Advanced options of a Windows installer', () {
        setUp(() {
          image = image.copyWith(
            kind: ImageKind.windowsInstaller,
            volumeLabel: 'CCCOMA_X64FRE_EN-US_DV9',
          );
        });

        Future<void> pumpWindows(WidgetTester tester) async {
          await pumpPage(
            tester,
            ImageState.picked(image),
            driveState: DriveState.watched([stick]),
          );
          await tester.tap(find.text('Kingston Stick'));
          await tester.pumpAndSettle();
          await tester.tap(find.text('Advanced'));
          await tester.pumpAndSettle();
        }

        Future<void> confirm(WidgetTester tester) async {
          await tester.tap(flashLabel);
          await tester.pumpAndSettle();
          await tester.tap(find.text('Erase and Flash'));
          await tester.pumpAndSettle();
        }

        testWidgets('are collapsed in the Advanced panel, with MBR and the Image\'s label',
            (tester) async {
          await pumpPage(
            tester,
            ImageState.picked(image),
            driveState: DriveState.watched([stick]),
          );
          expect(findSemantics(extractOptions).hitTestable(), findsNothing);

          await tester.tap(find.text('Advanced'));
          await tester.pumpAndSettle();

          expect(find.text('MBR (BIOS and UEFI)'), findsOneWidget);
          expect(find.text('CCCOMA_X64F'), findsOneWidget);
        });

        testWidgets('are not offered for a Raw Image', (tester) async {
          image = image.copyWith(kind: ImageKind.hybridLinux);
          await pumpPage(
            tester,
            ImageState.picked(image),
            driveState: DriveState.watched([stick]),
          );

          await tester.tap(find.text('Advanced'));
          await tester.pumpAndSettle();

          expect(findSemantics(extractOptions), findsNothing);
        });

        testWidgets('flash with MBR and the Image\'s label unless changed',
            (tester) async {
          await pumpWindows(tester);

          await confirm(tester);

          verify(
            () => flashCubit.create(
              CreateFlash(
                image: image,
                drive: stick,
                verify: false,
                customization: const Customization(),
                volumeLabel: 'CCCOMA_X64F',
              ),
            ),
          ).called(1);
        });

        testWidgets('flash with the chosen partition scheme and label', (tester) async {
          await pumpWindows(tester);

          await tester.tap(find.byType(ComboBox<PartitionScheme>));
          await tester.pumpAndSettle();
          await tester.tap(find.text('GPT (UEFI only)'));
          await tester.pumpAndSettle();
          await tester.enterText(find.byType(TextBox), 'My Stick');
          await tester.pumpAndSettle();
          await confirm(tester);

          verify(
            () => flashCubit.create(
              CreateFlash(
                image: image,
                drive: stick,
                verify: false,
                customization: const Customization(),
                partitionScheme: PartitionScheme.gpt,
                volumeLabel: 'My Stick',
              ),
            ),
          ).called(1);
        });

        testWidgets('cannot flash with a label FAT32 refuses, and say why',
            (tester) async {
          await pumpWindows(tester);
          expect(flashEnabled(tester), isTrue);

          await tester.enterText(find.byType(TextBox), 'a.b');
          await tester.pumpAndSettle();

          expect(flashEnabled(tester), isFalse);
          expect(find.textContaining('A label cannot contain'), findsOneWidget);

          await tester.enterText(find.byType(TextBox), 'AB');
          await tester.pumpAndSettle();

          expect(flashEnabled(tester), isTrue);
        });

        testWidgets('cannot flash with an empty label', (tester) async {
          await pumpWindows(tester);

          await tester.enterText(find.byType(TextBox), '');
          await tester.pumpAndSettle();

          expect(flashEnabled(tester), isFalse);
          expect(find.text('Enter a label.'), findsOneWidget);
        });
      });

      group('Verification', () {
        testWidgets('offers "Verify after flashing", on, for a Raw Image',
            (tester) async {
          await pumpPage(
            tester,
            ImageState.picked(image),
            driveState: DriveState.watched([stick]),
          );

          expect(findSemantics(verifyAfterFlashCheckbox), findsOneWidget);
          expect(
            tester.widget<Checkbox>(find.byType(Checkbox)).checked,
            isTrue,
          );
        });

        testWidgets('hides it for an Image that is extracted', (tester) async {
          image = image.copyWith(kind: ImageKind.windowsInstaller);
          await pumpPage(
            tester,
            ImageState.picked(image),
            driveState: DriveState.watched([stick]),
          );

          expect(findSemantics(verifyAfterFlashCheckbox), findsNothing);
        });

        testWidgets('remembers a change through the PreferencesBloc',
            (tester) async {
          when(() => preferencesBloc.setVerifyAfterFlash(false))
              .thenAnswer((_) async {});
          await pumpPage(
            tester,
            ImageState.picked(image),
            driveState: DriveState.watched([stick]),
          );

          await tester.tap(find.text('Verify after flashing'));
          await tester.pumpAndSettle();

          verify(() => preferencesBloc.setVerifyAfterFlash(false)).called(1);
        });

        testWidgets('flashes without Verification once it is turned off',
            (tester) async {
          whenListen(
            preferencesBloc,
            const Stream<PreferencesState>.empty(),
            initialState:
                const PreferencesState.fetched(
        theme: ThemeMode.system,
        verifyAfterFlash: false,
      ),
          );
          await pumpPage(
            tester,
            ImageState.picked(image),
            driveState: DriveState.watched([stick]),
          );
          expect(
            tester.widget<Checkbox>(find.byType(Checkbox)).checked,
            isFalse,
          );
          await tester.tap(find.text('Kingston Stick'));
          await tester.pumpAndSettle();

          await tester.tap(flashLabel);
          await tester.pumpAndSettle();
          await tester.tap(find.text('Erase and Flash'));
          await tester.pumpAndSettle();

          verify(
            () => flashCubit.create(
              CreateFlash(
                image: image,
                drive: stick,
                verify: false,
                customization: const Customization().stock,
              ),
            ),
          ).called(1);
        });
      });

      testWidgets('makes the Flash step the active one while flashing',
          (tester) async {
        await pumpFlashState(tester, FlashState.creating(stick));

        final active = tester
            .widgetList<StepIndicator>(find.byType(StepIndicator))
            .where((step) => step.active)
            .map((step) => step.label);

        expect(active, ['Flash']);
        expect(findSemantics(flashProgressView), findsOneWidget);
        expect(findSemantics(driveStep), findsNothing);
      });

      testWidgets('shows the progress of the running Flash', (tester) async {
        await pumpFlashState(
          tester,
          FlashState.progressed(
            stick,
            const FlashProgress(
              phase: FlashPhase.writing,
              bytesDone: 50,
              bytesTotal: 100,
              elapsed: Duration(seconds: 1),
            ),
          ),
        );

        expect(find.text('Writing the Image'), findsOneWidget);
        expect(find.text('50%'), findsOneWidget);
      });

      testWidgets('shows the success screen, and "Flash another" starts over',
          (tester) async {
        await pumpFlashState(tester, const FlashState.created());
        expect(findSemantics(flashSuccessView), findsOneWidget);

        await tester.tap(find.text('Flash another'));
        await tester.pumpAndSettle();

        verify(() => flashCubit.reset()).called(1);
        expect(activeSteps(tester), ['Image']);
        expect(find.text(image.name), findsOneWidget);
        expect(find.text('Change Image'), findsOneWidget);
      });

      testWidgets('explains a failed Flash and lets the user go back to the Drive step',
          (tester) async {
        await pumpFlashState(
          tester,
          FlashState.errorCreating(FlashError(FlashErrorReason.accessDenied)),
        );
        expect(findSemantics(flashErrorView), findsOneWidget);

        await tester.tap(find.text('Back'));
        await tester.pumpAndSettle();

        verify(() => flashCubit.reset()).called(1);
        expect(activeSteps(tester), ['Drive']);
      });

      testWidgets('asks before cancelling, and keeps flashing when declined',
          (tester) async {
        await pumpFlashState(tester, FlashState.creating(stick));

        await tester.tap(find.text('Cancel Flash'));
        await settleRunning(tester);
        expect(findSemantics(stopFlashDialog), findsOneWidget);
        expect(find.textContaining('unusable'), findsOneWidget);

        await tester.tap(find.text('Keep flashing'));
        await settleRunning(tester);

        verifyNever(() => flashCubit.delete(any()));
      });

      testWidgets('cancels the Flash onto the chosen Drive once confirmed',
          (tester) async {
        final states = StreamController<FlashState>();
        whenListen(
          flashCubit,
          states.stream,
          initialState: const FlashState.initial(),
        );
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick]),
        );
        await tester.tap(find.text('Kingston Stick'));
        await settleRunning(tester);
        await tester.tap(flashLabel);
        await settleRunning(tester);
        await tester.tap(find.text('Erase and Flash'));
        await settleRunning(tester);
        states.add(FlashState.creating(stick));
        await settleRunning(tester);

        await tester.tap(find.text('Cancel Flash'));
        await settleRunning(tester);
        await tester.tap(find.text('Cancel the Flash'));
        await settleRunning(tester);
        unawaited(states.close());

        verify(() => flashCubit.delete(DeleteFlash(drive: stick))).called(1);
      });

      testWidgets('shows the cancellation as in progress until the core stops',
          (tester) async {
        await pumpFlashState(tester, const FlashState.deleting());

        expect(findSemantics(flashProgressView), findsOneWidget);
        expect(find.text('Cancelling…'), findsOneWidget);
      });

      testWidgets('says the Flash was cancelled, and "Back" returns to the Drive step',
          (tester) async {
        await pumpFlashState(tester, const FlashState.deleted());
        expect(findSemantics(flashCancelledView), findsOneWidget);

        await tester.tap(find.text('Back'));
        await tester.pumpAndSettle();

        verify(() => flashCubit.reset()).called(1);
        expect(activeSteps(tester), ['Drive']);
      });

      testWidgets('moves on to the Flash step once the Flash is requested',
          (tester) async {
        final states = StreamController<FlashState>();
        whenListen(
          flashCubit,
          states.stream,
          initialState: const FlashState.initial(),
        );
        await pumpPage(
          tester,
          ImageState.picked(image),
          driveState: DriveState.watched([stick]),
        );
        expect(activeSteps(tester), ['Drive']);

        states.add(FlashState.creating(stick));
        await settleRunning(tester);
        unawaited(states.close());

        expect(activeSteps(tester), ['Flash']);
        expect(findSemantics(flashProgressView), findsOneWidget);
      });
    });
  });
}
