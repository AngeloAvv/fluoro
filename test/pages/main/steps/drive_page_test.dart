import 'dart:async';

import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/cubits/drive/drive_cubit.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/step_indicator.dart';

import '../../../fixtures/models/drive/drive_fixture_factory.dart';
import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/main_flow_mocks.dart';
import '../../../utils/main_test_router.dart';
import '../../../utils/utils.dart';

void main() {
  late MainFlowMocks mocks;

  late Image linux;
  late Drive stick;

  setUp(() {
    mocks = MainFlowMocks();

    linux = ImageFixture.factory().makeSingle().copyWith(
      kind: ImageKind.hybridLinux,
      sizeBytes: 1024,
    );
    stick = DriveFixture.factory().makeSingle().copyWith(
      name: 'Kingston Stick',
      sizeBytes: 16 * 1024 * 1024 * 1024,
    );
    whenListen(
      mocks.image,
      const Stream<ImageState>.empty(),
      initialState: ImageState.picked(linux),
    );
    whenListen(
      mocks.drive,
      const Stream<DriveState>.empty(),
      initialState: DriveState.watched([stick]),
    );
  });

  Future<void> pumpDrivePage(WidgetTester tester) => pumpSteps(
    tester,
    steps: const [ImageRoute(), DriveRoute()],
    providers: mocks.providers,
  );

  List<String> activeSteps(WidgetTester tester) => tester
      .widgetList<StepIndicator>(find.byType(StepIndicator))
      .where((step) => step.active)
      .map((step) => step.label)
      .toList(growable: false);

  group('DrivePage', () {
    testWidgets('shows the Drives next to the chosen Image', (tester) async {
      await pumpDrivePage(tester);

      expect(activeSteps(tester), ['Drive']);
      expect(findSemantics(driveStep), findsOneWidget);
      expect(find.text(linux.name), findsOneWidget);
      expect(find.text('Kingston Stick'), findsOneWidget);
    });

    testWidgets('goes back to the Image step', (tester) async {
      await pumpDrivePage(tester);

      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();

      expect(activeSteps(tester), ['Image']);
    });

    testWidgets('moves on to the Flash step once a Flash is requested', (
      tester,
    ) async {
      final states = StreamController<FlashState>();
      whenListen(
        mocks.flash,
        states.stream,
        initialState: const FlashState.initial(),
      );
      await pumpDrivePage(tester);

      states.add(FlashState.creating(stick));
      await tester.pump();
      await tester.pump(const Duration(milliseconds: 100));
      unawaited(states.close());

      expect(activeSteps(tester), ['Flash']);
    });
  });
}
