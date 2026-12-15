import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/image_drop_target.dart';

import '../../../utils/utils.dart';

void main() {
  group('ImageDropTarget', () {
    testWidgets('exposes its semantics identifier', (tester) async {
      await tester.pumpWidget(
        const TestApp(home: ImageDropTarget(child: Text('content'))),
      );

      expect(findSemantics(imageDropTarget), findsOneWidget);
    });

    testWidgets('renders its child', (tester) async {
      await tester.pumpWidget(
        const TestApp(home: ImageDropTarget(child: Text('content'))),
      );

      expect(find.text('content'), findsOneWidget);
    });
  });
}
