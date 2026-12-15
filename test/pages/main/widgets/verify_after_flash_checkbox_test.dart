import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/verify_after_flash_checkbox.dart';

import '../../../utils/utils.dart';

void main() {
  group('VerifyAfterFlashCheckbox', () {
    testWidgets('exposes its semantics identifier and its label',
        (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: const VerifyAfterFlashCheckbox(checked: true),
        ),
      );
      await tester.pumpAndSettle();

      expect(findSemantics(verifyAfterFlashCheckbox), findsOneWidget);
      expect(find.text('Verify after flashing'), findsOneWidget);
    });

    testWidgets('reflects whether it is checked', (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: const VerifyAfterFlashCheckbox(checked: false),
        ),
      );
      await tester.pumpAndSettle();

      expect(tester.widget<Checkbox>(find.byType(Checkbox)).checked, isFalse);
    });

    testWidgets('forwards the new value when tapped', (tester) async {
      final values = <bool>[];
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: VerifyAfterFlashCheckbox(checked: true, onChanged: values.add),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Verify after flashing'));
      await tester.pumpAndSettle();

      expect(values, [false]);
    });
  });
}
