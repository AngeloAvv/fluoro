import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/flash_success_view.dart';

import '../../../utils/utils.dart';

void main() {
  group('FlashSuccessView', () {
    testWidgets('tells the Drive is ready and exposes its identifiers', (tester) async {
      await tester.pumpWidget(
        TestApp(localizationsEnabled: true, home: const FlashSuccessView()),
      );
      await tester.pumpAndSettle();

      expect(findSemantics(flashSuccessView), findsOneWidget);
      expect(findSemantics(flashAnotherButton), findsOneWidget);
      expect(find.text('Flash complete'), findsOneWidget);
    });

    testWidgets('forwards the tap on "Flash another" to onFlashAnother', (tester) async {
      var taps = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: FlashSuccessView(onFlashAnother: () => taps++),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Flash another'));
      await tester.pumpAndSettle();

      expect(taps, 1);
    });
  });
}
