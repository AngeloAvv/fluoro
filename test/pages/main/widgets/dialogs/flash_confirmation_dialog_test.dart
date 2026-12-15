import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/dialogs/flash_confirmation_dialog.dart';

import '../../../../fixtures/models/drive/drive_fixture_factory.dart';
import '../../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../../utils/utils.dart';

void main() {
  late Image image;
  late Drive drive;

  setUp(() {
    image = ImageFixture.factory().makeSingle().copyWith(
      path: '/home/me/ubuntu.iso',
      kind: ImageKind.hybridLinux,
    );
    drive = DriveFixture.factory().makeSingle().copyWith(name: 'Kingston Stick');
  });

  Future<void> pumpDialog(
    WidgetTester tester, {
    GestureTapCallback? onConfirmed,
    GestureTapCallback? onDismissed,
  }) async {
    await tester.pumpWidget(
      TestApp(
        localizationsEnabled: true,
        home: Builder(
          builder: (context) => Button(
            onPressed: () => showDialog<void>(
              context: context,
              builder: (_) => FlashConfirmationDialog(
                image: image,
                drive: drive,
                onConfirmed: onConfirmed,
                onDismissed: onDismissed,
              ),
            ),
            child: const Text('open'),
          ),
        ),
      ),
    );
    await tester.tap(find.text('open'));
    await tester.pumpAndSettle();
  }

  group('FlashConfirmationDialog', () {
    testWidgets('warns that all data on the Drive will be erased', (tester) async {
      await pumpDialog(tester);

      expect(findSemantics(flashConfirmationDialog), findsOneWidget);
      expect(findSemantics(confirmFlashButton), findsOneWidget);
      expect(findSemantics(cancelFlashButton), findsOneWidget);
      expect(find.text('Erase this Drive?'), findsOneWidget);
      expect(
        find.text(
          'All data on Kingston Stick will be erased and replaced by ubuntu.iso. This cannot be undone.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('closes, then calls onConfirmed when confirmed', (tester) async {
      var confirmed = 0;
      var dismissed = 0;
      await pumpDialog(
        tester,
        onConfirmed: () => confirmed++,
        onDismissed: () => dismissed++,
      );

      await tester.tap(find.text('Erase and Flash'));
      await tester.pumpAndSettle();

      expect(confirmed, 1);
      expect(dismissed, 0);
      expect(findSemantics(flashConfirmationDialog), findsNothing);
    });

    testWidgets('closes, then calls onDismissed when cancelled', (tester) async {
      var confirmed = 0;
      var dismissed = 0;
      await pumpDialog(
        tester,
        onConfirmed: () => confirmed++,
        onDismissed: () => dismissed++,
      );

      await tester.tap(find.text('Cancel'));
      await tester.pumpAndSettle();

      expect(confirmed, 0);
      expect(dismissed, 1);
      expect(findSemantics(flashConfirmationDialog), findsNothing);
    });

    group('with an Image of unknown kind', () {
      setUp(() => image = image.copyWith(kind: ImageKind.unknown));

      testWidgets('warns and keeps the action disabled until acknowledged',
          (tester) async {
        var confirmed = 0;
        await pumpDialog(tester, onConfirmed: () => confirmed++);

        expect(findSemantics(confirmUnknownImageCheckbox), findsOneWidget);
        expect(find.textContaining('does not recognize ubuntu.iso'), findsOneWidget);

        await tester.tap(find.text('Erase and Flash'));
        await tester.pumpAndSettle();

        expect(confirmed, 0);
        expect(findSemantics(flashConfirmationDialog), findsOneWidget);
      });

      testWidgets('confirms once the user ticked the checkbox', (tester) async {
        var confirmed = 0;
        await pumpDialog(tester, onConfirmed: () => confirmed++);

        await tester.tap(find.text('I understand, copy it Raw anyway'));
        await tester.pumpAndSettle();
        await tester.tap(find.text('Erase and Flash'));
        await tester.pumpAndSettle();

        expect(confirmed, 1);
        expect(findSemantics(flashConfirmationDialog), findsNothing);
      });
    });

    testWidgets('shows no acknowledgement for a recognized Image', (tester) async {
      await pumpDialog(tester);

      expect(findSemantics(confirmUnknownImageCheckbox), findsNothing);
    });
  });
}
