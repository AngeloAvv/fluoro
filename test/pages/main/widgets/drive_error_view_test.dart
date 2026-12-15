import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/drive_error.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/drive_error_view.dart';

import '../../../utils/utils.dart';

void main() {
  group('DriveErrorView', () {
    testWidgets('exposes its semantics identifiers', (tester) async {
      await tester.pumpWidget(
        TestApp(
          home: DriveErrorView(error: DriveError(DriveErrorReason.unavailable)),
        ),
      );

      expect(findSemantics(driveErrorView), findsOneWidget);
      expect(findSemantics(retryDrivesButton), findsOneWidget);
    });

    testWidgets('explains that the disk service cannot be reached',
        (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: DriveErrorView(error: DriveError(DriveErrorReason.unavailable)),
        ),
      );
      await tester.pumpAndSettle();

      expect(
        find.text(
          'Fluoro could not list your Drives. Make sure the disk service of your system (udisks2 on Linux) is running.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('forwards the tap to onRetry', (tester) async {
      var retries = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: DriveErrorView(
            error: DriveError(DriveErrorReason.unsupported),
            onRetry: () => retries++,
          ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Try again'));
      await tester.pumpAndSettle();

      expect(retries, 1);
    });
  });
}
