import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/flash/volume_label_error.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/volume_label_field.dart';

import '../../../utils/utils.dart';

void main() {
  group('VolumeLabelField', () {
    Future<void> pumpField(
      WidgetTester tester, {
      String initialValue = 'WINDOWS',
      VolumeLabelError? error,
      ValueChanged<String>? onChanged,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: VolumeLabelField(
            initialValue: initialValue,
            error: error,
            onChanged: onChanged,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifier and its label', (
      tester,
    ) async {
      await pumpField(tester);

      expect(findSemantics(volumeLabelField), findsOneWidget);
      expect(find.text('Volume label'), findsOneWidget);
    });

    testWidgets('is prefilled', (tester) async {
      await pumpField(tester, initialValue: 'CCCOMA_X64F');

      expect(find.text('CCCOMA_X64F'), findsOneWidget);
    });

    testWidgets('forwards what is typed', (tester) async {
      final texts = <String>[];
      await pumpField(tester, onChanged: texts.add);

      await tester.enterText(find.byType(TextBox), 'MY STICK');
      await tester.pumpAndSettle();

      expect(texts, ['MY STICK']);
    });

    testWidgets('shows no message while the label is valid', (tester) async {
      await pumpField(tester);

      expect(find.text('Enter a label.'), findsNothing);
      expect(find.textContaining('at most 11'), findsNothing);
    });

    testWidgets('says why a label is refused', (tester) async {
      const messages = {
        VolumeLabelError.empty: 'Enter a label.',
        VolumeLabelError.tooLong: 'A label holds at most 11 characters.',
        VolumeLabelError.forbiddenCharacter: 'A label cannot contain accents',
      };

      for (final MapEntry(key: error, value: message) in messages.entries) {
        await pumpField(tester, error: error);

        expect(find.textContaining(message), findsOneWidget, reason: '$error');
      }
    });
  });
}
