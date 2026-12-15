import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/flash_actions.dart';

import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/utils.dart';

void main() {
  group('FlashActions', () {
    late Image raw;
    late Image windows;

    setUp(() {
      raw = ImageFixture.factory().makeSingle().copyWith(
        kind: ImageKind.hybridLinux,
      );
      windows = ImageFixture.factory().makeSingle().copyWith(
        kind: ImageKind.windowsInstaller,
      );
    });

    Future<void> pump(
      WidgetTester tester,
      Image image, {
      GestureTapCallback? onFlash,
      ValueChanged<bool>? onVerifyChanged,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: FlashActions(
            image: image,
            verify: true,
            onVerifyChanged: onVerifyChanged,
            onFlash: onFlash,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets(
      'offers the Verification and the Flash button for a Raw Image',
      (tester) async {
        await pump(tester, raw);

        expect(findSemantics(verifyAfterFlashCheckbox), findsOneWidget);
        expect(findSemantics(flashButton), findsOneWidget);
      },
    );

    testWidgets('offers no Verification for a Windows installer', (
      tester,
    ) async {
      await pump(tester, windows);

      expect(findSemantics(verifyAfterFlashCheckbox), findsNothing);
      expect(findSemantics(flashButton), findsOneWidget);
    });

    testWidgets('disables the Flash button without a callback', (tester) async {
      await pump(tester, raw);

      expect(
        tester.widget<FilledButton>(find.byType(FilledButton)).onPressed,
        isNull,
      );
    });

    testWidgets('forwards the Flash press and the Verification change', (
      tester,
    ) async {
      var flashed = 0;
      final verifications = <bool>[];
      await pump(
        tester,
        raw,
        onFlash: () => flashed++,
        onVerifyChanged: verifications.add,
      );

      await tester.tap(find.byType(FilledButton));
      await tester.tap(find.text('Verify after flashing'));
      await tester.pumpAndSettle();

      expect(flashed, 1);
      expect(verifications, [false]);
    });
  });
}
