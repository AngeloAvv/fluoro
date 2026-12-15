import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/features/theme/extensions/fluoro_colors_extension.dart';
import 'package:fluoro/features/theme/models/dark/theme.dart';
import 'package:fluoro/features/theme/models/fluoro_colors.dart';
import 'package:fluoro/features/theme/models/light/theme.dart';

import '../../../utils/utils.dart';

void main() {
  group('BuildContextFluoroColors', () {
    Future<FluoroColors> colorsOf(
      WidgetTester tester,
      FluentThemeData theme,
    ) async {
      late FluoroColors colors;
      await tester.pumpWidget(
        TestApp(
          theme: theme,
          home: Builder(
            builder: (context) {
              colors = context.fluoroColors;

              return const SizedBox.shrink();
            },
          ),
        ),
      );

      return colors;
    }

    testWidgets('are the light colors under the light theme', (tester) async {
      expect(await colorsOf(tester, lightTheme), lightFluoroColors);
    });

    testWidgets('are the dark colors under the dark theme', (tester) async {
      expect(await colorsOf(tester, darkTheme), darkFluoroColors);
    });

    test('differ between the brightnesses where the background does', () {
      expect(
        lightFluoroColors.stepActiveLabel,
        isNot(darkFluoroColors.stepActiveLabel),
      );
      expect(lightFluoroColors.fieldError, isNot(darkFluoroColors.fieldError));
    });
  });
}
