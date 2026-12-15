import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/flash_error_view.dart';

import '../../../utils/utils.dart';

void main() {
  group('FlashErrorView', () {
    testWidgets('explains why the Flash failed and exposes its identifiers',
        (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: FlashErrorView(error: FlashError(FlashErrorReason.systemDrive)),
        ),
      );
      await tester.pumpAndSettle();

      expect(findSemantics(flashErrorView), findsOneWidget);
      expect(findSemantics(flashBackButton), findsOneWidget);
      expect(find.text('The Flash failed'), findsOneWidget);
      expect(
        find.text(
          'This Drive is the one your computer runs from. Fluoro will never write to it.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('forwards the tap on Back to onBack', (tester) async {
      var taps = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: FlashErrorView(
            error: FlashError(FlashErrorReason.writeFailed),
            onBack: () => taps++,
          ),
        ),
      );
      await tester.pumpAndSettle();

      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();

      expect(taps, 1);
    });

    for (final (reason, message) in [
      (
        FlashErrorReason.accessDenied,
        'Access to the Drive was refused. Fluoro needs your permission to write to it.',
      ),
      (
        FlashErrorReason.driveRemoved,
        'The Drive was unplugged during the Flash. Plug it back in and start over.',
      ),
      (
        FlashErrorReason.customizationFailed,
        'Fluoro could not apply the Windows customization to the installer. Try again, or turn the customization off.',
      ),
      (
        FlashErrorReason.notEnoughTemporarySpace,
        'There is not enough free space for the temporary files needed to prepare the Windows image. Free some space on your disk, or on the disk used for temporary files, and try again.',
      ),
      (
        FlashErrorReason.conversionFailed,
        'Fluoro could not prepare the Windows image on this computer. Nothing was written to the Drive. Try again, or use another Windows image.',
      ),
      (
        FlashErrorReason.writeFailed,
        'Writing to the Drive failed. The Drive may be faulty or full.',
      ),
    ]) {
      testWidgets('gives its own explanation for $reason', (tester) async {
        await tester.pumpWidget(
          TestApp(
            localizationsEnabled: true,
            home: FlashErrorView(error: FlashError(reason)),
          ),
        );
        await tester.pumpAndSettle();

        expect(find.text(message), findsOneWidget);
      });
    }
  });
}
