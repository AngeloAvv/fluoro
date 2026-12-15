import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/buttons/back_step_button.dart';

import '../../../../utils/utils.dart';

void main() {
  group('BackStepButton', () {
    testWidgets('exposes its semantics identifier', (tester) async {
      await tester.pumpWidget(TestApp(home: BackStepButton(onPressed: () {})));

      expect(findSemantics(stepBackButton), findsOneWidget);
    });

    testWidgets('forwards the tap to onPressed', (tester) async {
      var presses = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: BackStepButton(onPressed: () => presses++),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();

      expect(presses, 1);
    });
  });
}
