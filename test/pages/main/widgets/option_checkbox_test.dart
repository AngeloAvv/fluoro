import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/widgets/option_checkbox.dart';

import '../../../utils/utils.dart';

void main() {
  group('OptionCheckbox', () {
    const identifier = 'an_option';
    const label = 'An option';

    Future<void> pump(
      WidgetTester tester, {
      required bool checked,
      ValueChanged<bool>? onChanged,
    }) async {
      await tester.pumpWidget(
        TestApp(
          home: OptionCheckbox(
            identifier: identifier,
            checked: checked,
            width: 200,
            label: label,
            onChanged: onChanged,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifier and its label', (
      tester,
    ) async {
      await pump(tester, checked: true);

      expect(findSemantics(identifier), findsOneWidget);
      expect(find.text(label), findsOneWidget);
      expect(tester.widget<Checkbox>(find.byType(Checkbox)).checked, isTrue);
    });

    testWidgets('forwards the new value when tapped', (tester) async {
      final values = <bool>[];
      await pump(tester, checked: true, onChanged: values.add);

      await tester.tap(find.text(label));
      await tester.pumpAndSettle();

      expect(values, [false]);
    });

    testWidgets('is disabled without a callback', (tester) async {
      await pump(tester, checked: false);

      expect(tester.widget<Checkbox>(find.byType(Checkbox)).onChanged, isNull);
    });
  });
}
