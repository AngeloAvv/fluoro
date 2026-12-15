import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/buttons/next_step_button.dart';

import '../../../../utils/utils.dart';

void main() {
  group('NextStepButton', () {
    testWidgets('exposes its semantics identifier', (tester) async {
      await tester.pumpWidget(TestApp(home: NextStepButton(onPressed: () {})));

      expect(findSemantics(stepNextButton), findsOneWidget);
    });

    testWidgets('forwards the tap to onPressed', (tester) async {
      var presses = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: NextStepButton(onPressed: () => presses++),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Next'));
      await tester.pumpAndSettle();

      expect(presses, 1);
    });

    testWidgets('is disabled without a callback', (tester) async {
      await tester.pumpWidget(
        TestApp(localizationsEnabled: true, home: const NextStepButton()),
      );
      await tester.pumpAndSettle();

      expect(
        tester.widget<FilledButton>(find.byType(FilledButton)).onPressed,
        isNull,
      );
    });
  });
}
