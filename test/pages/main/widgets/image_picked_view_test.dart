import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/image_picked_view.dart';

import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/utils.dart';

void main() {
  group('ImagePickedView', () {
    late Image image;

    setUp(() {
      image = ImageFixture.factory().makeSingle();
    });

    Future<void> pump(WidgetTester tester, ImagePickedView view) async {
      await tester.pumpWidget(TestApp(localizationsEnabled: true, home: view));
      await tester.pumpAndSettle();
    }

    testWidgets('shows the Image with Change Image and Next, no Back', (
      tester,
    ) async {
      await pump(tester, ImagePickedView(image: image, onChangeImage: () {}));

      expect(find.text(image.name), findsOneWidget);
      expect(find.text('Change Image'), findsOneWidget);
      expect(find.text('Next'), findsOneWidget);
      expect(find.text('Back'), findsNothing);
    });

    testWidgets('forwards Change Image and Next', (tester) async {
      var changes = 0;
      var nexts = 0;
      await pump(
        tester,
        ImagePickedView(
          image: image,
          onChangeImage: () => changes++,
          onNext: () => nexts++,
        ),
      );

      await tester.tap(find.text('Change Image'));
      await tester.tap(find.text('Next'));
      await tester.pumpAndSettle();

      expect(changes, 1);
      expect(nexts, 1);
      expect(findSemantics(stepNextButton), findsOneWidget);
    });
  });
}
