import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/settings/semantics/settings_semantics.dart';
import 'package:fluoro/pages/settings/widgets/theme_tile.dart';

import '../../../utils/test_app.dart';

void main() {
  group('ThemeTile', () {
    late ThemeMode theme;

    setUp(() {
      theme = ThemeMode.dark;
    });

    testWidgets('exposes its semantics identifier', (tester) async {
      await tester.pumpWidget(TestApp(home: ThemeTile(theme)));

      expect(
        find.byWidgetPredicate(
          (widget) =>
              widget is Semantics && widget.properties.identifier == themeTile,
        ),
        findsOneWidget,
      );
    });

    testWidgets('shows the selected theme', (tester) async {
      await tester.pumpWidget(TestApp(home: ThemeTile(theme)));

      expect(
        find.byWidgetPredicate(
          (widget) => widget is ComboBox<ThemeMode> && widget.value == theme,
        ),
        findsOneWidget,
      );
    });

    testWidgets('forwards the chosen theme to onChanged', (tester) async {
      ThemeMode? chosen;

      await tester.pumpWidget(
        TestApp(
          home: ThemeTile(theme, onChanged: (value) => chosen = value),
        ),
      );

      await tester.tap(find.byType(ComboBox<ThemeMode>));
      await tester.pumpAndSettle();
      await tester.tap(find.text(ThemeMode.light.name).last);
      await tester.pumpAndSettle();

      expect(chosen, ThemeMode.light);
    });
  });
}
