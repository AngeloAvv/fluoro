import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/image_error.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/image_error_view.dart';

import '../../../utils/utils.dart';

void main() {
  group('ImageErrorView', () {
    late ImageError error;

    setUp(() {
      error = ImageError(ImageErrorReason.notAnImage);
    });

    testWidgets('exposes its semantics identifiers', (tester) async {
      await tester.pumpWidget(TestApp(home: ImageErrorView(error: error)));

      expect(findSemantics(imageErrorView), findsOneWidget);
      expect(findSemantics(selectAnotherImageButton), findsOneWidget);
    });

    testWidgets('explains why the file cannot be used', (tester) async {
      await tester.pumpWidget(
        TestApp(localizationsEnabled: true, home: ImageErrorView(error: error)),
      );
      await tester.pumpAndSettle();

      expect(find.text('This file is not a disk image.'), findsOneWidget);
    });

    testWidgets('explains an unreadable file', (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageErrorView(error: ImageError(ImageErrorReason.unreadable)),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('The file could not be read.'), findsOneWidget);
    });

    testWidgets('forwards the tap to onSelect so the Image can be replaced',
        (tester) async {
      var selected = 0;

      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageErrorView(error: error, onSelect: () => selected++),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.text('Select Image'));
      await tester.pumpAndSettle();

      expect(selected, 1);
    });
  });
}
