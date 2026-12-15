import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/image_recap_column.dart';

import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/utils.dart';

void main() {
  group('ImageRecapColumn', () {
    late Image image;

    setUp(() {
      image = ImageFixture.factory().makeSingle();
    });

    Future<void> pump(
      WidgetTester tester,
      Image image, {
      GestureTapCallback? onBack,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageRecapColumn(
            image: image,
            customization: const Customization(),
            onBack: onBack,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('recaps the Customization of a Windows installer', (
      tester,
    ) async {
      await pump(tester, image.copyWith(kind: ImageKind.windowsInstaller));

      expect(findSemantics(customizationRecap), findsOneWidget);
      expect(find.text(image.name), findsOneWidget);
    });

    testWidgets('has no Customization to recap for any other Image', (
      tester,
    ) async {
      await pump(tester, image.copyWith(kind: ImageKind.hybridLinux));

      expect(findSemantics(customizationRecap), findsNothing);
    });

    testWidgets('offers Back only, and forwards it', (tester) async {
      var backs = 0;
      await pump(tester, image, onBack: () => backs++);

      expect(find.text('Next'), findsNothing);
      expect(find.text('Change Image'), findsNothing);
      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();

      expect(backs, 1);
    });
  });
}
