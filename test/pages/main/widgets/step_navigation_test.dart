import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/step_navigation.dart';

import '../../../utils/utils.dart';

void main() {
  group('StepNavigation', () {
    Future<void> pump(WidgetTester tester, StepNavigation navigation) async {
      await tester.pumpWidget(
        TestApp(localizationsEnabled: true, home: navigation),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifier', (tester) async {
      await pump(tester, const StepNavigation());

      expect(findSemantics(stepNavigation), findsOneWidget);
    });

    testWidgets('shows Back and Next by default', (tester) async {
      await pump(tester, const StepNavigation());

      expect(find.text('Back'), findsOneWidget);
      expect(find.text('Next'), findsOneWidget);
    });

    testWidgets('leaves out Back on the first step', (tester) async {
      await pump(tester, const StepNavigation(showBack: false));

      expect(find.text('Back'), findsNothing);
      expect(find.text('Next'), findsOneWidget);
    });

    testWidgets('leaves out Next on the last step', (tester) async {
      await pump(tester, const StepNavigation(showNext: false));

      expect(find.text('Back'), findsOneWidget);
      expect(find.text('Next'), findsNothing);
    });

    testWidgets('forwards the taps', (tester) async {
      var backs = 0;
      var nexts = 0;
      await pump(
        tester,
        StepNavigation(onBack: () => backs++, onNext: () => nexts++),
      );

      await tester.tap(find.text('Back'));
      await tester.tap(find.text('Next'));
      await tester.pumpAndSettle();

      expect(backs, 1);
      expect(nexts, 1);
    });

    testWidgets('disables Next without onNext', (tester) async {
      await pump(tester, const StepNavigation());

      expect(
        tester.widget<FilledButton>(find.byType(FilledButton)).onPressed,
        isNull,
      );
    });
  });
}
