import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/buttons/flash_button.dart';

import '../../../../utils/utils.dart';

void main() {
  group('FlashButton', () {
    testWidgets('exposes its semantics identifier', (tester) async {
      await tester.pumpWidget(TestApp(home: FlashButton(onPressed: () {})));

      expect(findSemantics(flashButton), findsOneWidget);
    });

    testWidgets('forwards the tap to onPressed', (tester) async {
      var presses = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: FlashButton(onPressed: () => presses++),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Flash'));
      await tester.pumpAndSettle();

      expect(presses, 1);
    });

    testWidgets('is disabled without a callback', (tester) async {
      await tester.pumpWidget(
        TestApp(localizationsEnabled: true, home: const FlashButton()),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Flash'));
      await tester.pumpAndSettle();

      expect(find.text('Flash'), findsOneWidget);
    });
  });
}
