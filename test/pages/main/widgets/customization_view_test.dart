import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/customization_view.dart';

import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/utils.dart';

void main() {
  group('CustomizationView', () {
    late Image image;

    setUp(() {
      image = ImageFixture.factory().makeSingle().copyWith(
        kind: ImageKind.windowsInstaller,
      );
    });

    Future<void> pump(
      WidgetTester tester,
      Customization customization, {
      GestureTapCallback? onBack,
      GestureTapCallback? onNext,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: CustomizationView(
            image: image,
            customization: customization,
            onBack: onBack,
            onNext: onNext,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    FilledButton nextButton(WidgetTester tester) =>
        tester.widget<FilledButton>(find.byType(FilledButton));

    testWidgets('shows the Image and the Customization, without Change Image', (
      tester,
    ) async {
      await pump(tester, const Customization());

      expect(find.text(image.name), findsOneWidget);
      expect(findSemantics(customizationStep), findsOneWidget);
      expect(find.text('Change Image'), findsNothing);
    });

    testWidgets('forwards Back and Next', (tester) async {
      var backs = 0;
      var nexts = 0;
      await pump(
        tester,
        const Customization(),
        onBack: () => backs++,
        onNext: () => nexts++,
      );

      await tester.tap(find.text('Back'));
      await tester.tap(find.text('Next'));
      await tester.pumpAndSettle();

      expect(backs, 1);
      expect(nexts, 1);
    });

    testWidgets('disables Next while the Customization is invalid', (
      tester,
    ) async {
      await pump(
        tester,
        const Customization(createLocalAccount: true),
        onNext: () {},
      );

      expect(nextButton(tester).onPressed, isNull);
    });

    testWidgets('enables Next once the Customization is valid', (tester) async {
      await pump(
        tester,
        const Customization(createLocalAccount: true, localAccountName: 'Ada'),
        onNext: () {},
      );

      expect(nextButton(tester).onPressed, isNotNull);
    });
  });
}
