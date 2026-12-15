import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/flash_cancelled_view.dart';

import '../../../utils/utils.dart';

void main() {
  group('FlashCancelledView', () {
    testWidgets('says the Drive is unusable and nothing was done to it',
        (tester) async {
      await tester.pumpWidget(
        TestApp(localizationsEnabled: true, home: const FlashCancelledView()),
      );
      await tester.pumpAndSettle();

      expect(findSemantics(flashCancelledView), findsOneWidget);
      expect(find.text('Flash cancelled'), findsOneWidget);
      expect(find.textContaining('unusable'), findsOneWidget);
      expect(find.textContaining('did not format or restore'), findsOneWidget);
    });

    testWidgets('lets the user go back', (tester) async {
      var backs = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: FlashCancelledView(onBack: () => backs++),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();

      expect(backs, 1);
    });
  });
}
