import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/buttons/stop_flash_button.dart';

import '../../../../utils/utils.dart';

void main() {
  Future<void> pumpButton(
    WidgetTester tester, {
    bool stopping = false,
    GestureTapCallback? onPressed,
  }) async {
    await tester.pumpWidget(
      TestApp(
        localizationsEnabled: true,
        home: StopFlashButton(stopping: stopping, onPressed: onPressed),
      ),
    );
    await tester.pumpAndSettle();
  }

  group('StopFlashButton', () {
    testWidgets('exposes its semantics identifier', (tester) async {
      await pumpButton(tester, onPressed: () {});

      expect(findSemantics(stopFlashButton), findsOneWidget);
    });

    testWidgets('forwards the tap to onPressed', (tester) async {
      var presses = 0;
      await pumpButton(tester, onPressed: () => presses++);

      await tester.tap(find.text('Cancel Flash'));
      await tester.pumpAndSettle();

      expect(presses, 1);
    });

    testWidgets('says it is cancelling, and ignores taps, while stopping',
        (tester) async {
      var presses = 0;
      await pumpButton(tester, stopping: true, onPressed: () => presses++);

      await tester.tap(find.text('Cancelling…'));
      await tester.pumpAndSettle();

      expect(presses, 0);
      expect(find.text('Cancel Flash'), findsNothing);
    });
  });
}
