import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/dialogs/stop_flash_dialog.dart';

import '../../../../utils/utils.dart';

void main() {
  Future<void> pumpDialog(
    WidgetTester tester, {
    GestureTapCallback? onConfirmed,
    GestureTapCallback? onDismissed,
  }) async {
    await tester.pumpWidget(
      TestApp(
        localizationsEnabled: true,
        home: Builder(
          builder: (context) => Button(
            onPressed: () => showDialog<void>(
              context: context,
              builder: (_) => StopFlashDialog(
                onConfirmed: onConfirmed,
                onDismissed: onDismissed,
              ),
            ),
            child: const Text('open'),
          ),
        ),
      ),
    );
    await tester.tap(find.text('open'));
    await tester.pumpAndSettle();
  }

  group('StopFlashDialog', () {
    testWidgets('warns that the Drive will be left unusable', (tester) async {
      await pumpDialog(tester);

      expect(findSemantics(stopFlashDialog), findsOneWidget);
      expect(findSemantics(confirmStopFlashButton), findsOneWidget);
      expect(findSemantics(keepFlashingButton), findsOneWidget);
      expect(find.text('Cancel the Flash?'), findsOneWidget);
      expect(find.textContaining('unusable'), findsOneWidget);
    });

    testWidgets('closes, then calls onConfirmed when confirmed', (tester) async {
      var confirmed = 0;
      var dismissed = 0;
      await pumpDialog(
        tester,
        onConfirmed: () => confirmed++,
        onDismissed: () => dismissed++,
      );

      await tester.tap(find.text('Cancel the Flash'));
      await tester.pumpAndSettle();

      expect(confirmed, 1);
      expect(dismissed, 0);
      expect(findSemantics(stopFlashDialog), findsNothing);
    });

    testWidgets('closes, then calls onDismissed when the Flash is kept',
        (tester) async {
      var confirmed = 0;
      var dismissed = 0;
      await pumpDialog(
        tester,
        onConfirmed: () => confirmed++,
        onDismissed: () => dismissed++,
      );

      await tester.tap(find.text('Keep flashing'));
      await tester.pumpAndSettle();

      expect(confirmed, 0);
      expect(dismissed, 1);
      expect(findSemantics(stopFlashDialog), findsNothing);
    });
  });
}
