import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/image_empty_view.dart';

import '../../../utils/utils.dart';

void main() {
  group('ImageEmptyView', () {
    testWidgets('exposes its semantics identifiers', (tester) async {
      await tester.pumpWidget(const TestApp(home: ImageEmptyView()));

      expect(findSemantics(imageEmptyView), findsOneWidget);
      expect(findSemantics(selectImageButton), findsOneWidget);
    });

    testWidgets('invites the user to pick or drop an Image', (tester) async {
      await tester.pumpWidget(
        const TestApp(localizationsEnabled: true, home: ImageEmptyView()),
      );
      await tester.pumpAndSettle();

      expect(find.text('Select an Image'), findsOneWidget);
      expect(find.text('Select Image'), findsOneWidget);
    });

    testWidgets('forwards the tap on the button to onSelect', (tester) async {
      var selected = 0;

      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageEmptyView(onSelect: () => selected++),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.text('Select Image'));
      await tester.pumpAndSettle();

      expect(selected, 1);
    });
  });
}
