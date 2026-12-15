import 'dart:async';

import 'package:auto_route/auto_route.dart';
import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/steps/drive_page.dart';
import 'package:fluoro/pages/main/widgets/step_indicator.dart';
import 'package:mocktail/mocktail.dart';

import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/main_flow_mocks.dart';
import '../../../utils/main_test_router.dart';
import '../../../utils/utils.dart';

void main() {
  late MainFlowMocks mocks;

  late Image windows;
  late Image linux;

  setUp(() {
    mocks = MainFlowMocks();

    final image = ImageFixture.factory().makeSingle();
    windows = image.copyWith(kind: ImageKind.windowsInstaller);
    linux = image.copyWith(kind: ImageKind.hybridLinux);
  });

  Future<void> pumpImagePage(
    WidgetTester tester,
    ImageState initial, {
    Stream<ImageState> states = const Stream<ImageState>.empty(),
    List<PageRouteInfo> steps = const [ImageRoute()],
  }) async {
    whenListen(mocks.image, states, initialState: initial);

    await pumpSteps(tester, steps: steps, providers: mocks.providers);
  }

  List<String> activeSteps(WidgetTester tester) => tester
      .widgetList<StepIndicator>(find.byType(StepIndicator))
      .where((step) => step.active)
      .map((step) => step.label)
      .toList(growable: false);

  group('ImagePage', () {
    testWidgets('invites the user to pick an Image', (tester) async {
      await pumpImagePage(tester, const ImageState.initial());

      expect(findSemantics(imageEmptyView), findsOneWidget);

      await tester.tap(find.text('Select Image'));
      await tester.pumpAndSettle();

      verify(() => mocks.image.pick()).called(1);
    });

    testWidgets('moves on to the Customization step with a Windows installer', (
      tester,
    ) async {
      final states = StreamController<ImageState>();
      await pumpImagePage(
        tester,
        const ImageState.initial(),
        states: states.stream,
      );

      states.add(ImageState.picked(windows));
      await tester.pumpAndSettle();
      unawaited(states.close());

      expect(activeSteps(tester), ['Customization']);
    });

    testWidgets('moves on to the Drive step with any other Image', (
      tester,
    ) async {
      final states = StreamController<ImageState>();
      await pumpImagePage(
        tester,
        const ImageState.initial(),
        states: states.stream,
      );

      states.add(ImageState.got(linux));
      await tester.pumpAndSettle();
      unawaited(states.close());

      expect(activeSteps(tester), ['Drive']);
    });

    testWidgets('does not move on when the Image changes behind another step', (
      tester,
    ) async {
      final states = StreamController<ImageState>();
      await pumpImagePage(
        tester,
        ImageState.picked(linux),
        states: states.stream,
        steps: const [ImageRoute(), DriveRoute()],
      );

      states.add(ImageState.got(linux));
      await tester.pumpAndSettle();
      unawaited(states.close());

      tester.element(find.byType(DrivePage)).router.pop();
      await tester.pumpAndSettle();

      expect(activeSteps(tester), ['Image']);
    });
  });
}
