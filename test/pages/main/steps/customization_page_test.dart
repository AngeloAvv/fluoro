import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/blocs/customization/customization_bloc.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/step_indicator.dart';

import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/main_flow_mocks.dart';
import '../../../utils/main_test_router.dart';
import '../../../utils/utils.dart';

void main() {
  late MainFlowMocks mocks;

  late Image windows;

  setUp(() {
    mocks = MainFlowMocks();

    windows = ImageFixture.factory().makeSingle().copyWith(
      kind: ImageKind.windowsInstaller,
    );
    whenListen(
      mocks.image,
      const Stream<ImageState>.empty(),
      initialState: ImageState.picked(windows),
    );
  });

  Future<void> pumpCustomizationPage(WidgetTester tester) => pumpSteps(
    tester,
    steps: const [ImageRoute(), CustomizationRoute()],
    providers: mocks.providers,
  );

  List<String> activeSteps(WidgetTester tester) => tester
      .widgetList<StepIndicator>(find.byType(StepIndicator))
      .where((step) => step.active)
      .map((step) => step.label)
      .toList(growable: false);

  group('CustomizationPage', () {
    testWidgets('shows the Image and what the user changes in Windows Setup', (
      tester,
    ) async {
      await pumpCustomizationPage(tester);

      expect(activeSteps(tester), ['Customization']);
      expect(findSemantics(customizationStep), findsOneWidget);
      expect(find.text(windows.name), findsOneWidget);
    });

    testWidgets('goes back to the Image step', (tester) async {
      await pumpCustomizationPage(tester);

      await tester.ensureVisible(find.text('Back'));
      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();

      expect(activeSteps(tester), ['Image']);
    });

    testWidgets('goes on to the Drive step', (tester) async {
      await pumpCustomizationPage(tester);

      await tester.ensureVisible(find.text('Next'));
      await tester.tap(find.text('Next'));
      await tester.pumpAndSettle();

      expect(activeSteps(tester), ['Drive']);
    });

    testWidgets('does not go on while the Customization is invalid', (
      tester,
    ) async {
      whenListen(
        mocks.customization,
        const Stream<CustomizationState>.empty(),
        initialState: const CustomizationState.got(
          Customization(createLocalAccount: true),
        ),
      );
      await pumpCustomizationPage(tester);

      await tester.tap(find.text('Next'), warnIfMissed: false);
      await tester.pumpAndSettle();

      expect(activeSteps(tester), ['Customization']);
    });
  });
}
