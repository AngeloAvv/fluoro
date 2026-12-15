import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/step_flow.dart';
import 'package:fluoro/pages/main/widgets/step_indicator.dart';

import '../../../utils/utils.dart';

void main() {
  group('StepFlow', () {
    testWidgets('exposes its semantics identifier', (tester) async {
      await tester.pumpWidget(
        const TestApp(home: StepFlow(showCustomization: false)),
      );

      expect(findSemantics(stepFlow), findsOneWidget);
    });

    testWidgets('shows Image, Drive and Flash without the Customization step',
        (tester) async {
      await tester.pumpWidget(
        const TestApp(
          localizationsEnabled: true,
          home: StepFlow(showCustomization: false),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byType(StepIndicator), findsNWidgets(3));
      expect(find.text('Image'), findsOneWidget);
      expect(find.text('Customization'), findsNothing);
      expect(find.text('Drive'), findsOneWidget);
      expect(find.text('Flash'), findsOneWidget);
    });

    testWidgets('adds the Customization step for a Windows installer',
        (tester) async {
      await tester.pumpWidget(
        const TestApp(
          localizationsEnabled: true,
          home: StepFlow(showCustomization: true),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.byType(StepIndicator), findsNWidgets(4));
      expect(find.text('Customization'), findsOneWidget);
    });

    testWidgets('highlights the active step', (tester) async {
      await tester.pumpWidget(
        const TestApp(
          localizationsEnabled: true,
          home: StepFlow(showCustomization: false, activeStep: FlowStep.drive),
        ),
      );
      await tester.pumpAndSettle();

      final active = tester
          .widgetList<StepIndicator>(find.byType(StepIndicator))
          .where((step) => step.active)
          .toList(growable: false);

      expect(active.map((step) => step.label), ['Drive']);
    });
  });
}
