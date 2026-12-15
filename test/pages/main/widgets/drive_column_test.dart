import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/drive_column.dart';

import '../../../fixtures/models/drive/drive_fixture_factory.dart';
import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/utils.dart';

void main() {
  const gib = 1024 * 1024 * 1024;

  group('DriveColumn', () {
    late Image image;
    late Drive stick;
    late List<DriveSelection> flashed;

    setUp(() {
      image = ImageFixture.factory().makeSingle().copyWith(
        kind: ImageKind.hybridLinux,
        sizeBytes: 2 * gib,
      );
      stick = DriveFixture.factory().makeSingle().copyWith(sizeBytes: 16 * gib);
      flashed = [];
    });

    Future<void> pump(
      WidgetTester tester, {
      List<Drive>? drives,
      bool customizationValid = true,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: DriveColumn(
            image: image,
            drives: drives ?? [stick],
            customizationValid: customizationValid,
            verify: true,
            onFlash: flashed.add,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    GestureTapCallback? flashPressed(WidgetTester tester) =>
        tester.widget<FilledButton>(find.byType(FilledButton)).onPressed;

    testWidgets('cannot flash until a Drive is chosen', (tester) async {
      await pump(tester);

      expect(flashPressed(tester), isNull);
    });

    testWidgets('flashes the chosen Drive with the default options', (
      tester,
    ) async {
      await pump(tester);

      await tester.tap(findSemantics(driveTile(stick.id)));
      await tester.pumpAndSettle();
      await tester.tap(find.byType(FilledButton));
      await tester.pumpAndSettle();

      expect(flashed, [
        (drive: stick, partitionScheme: PartitionScheme.mbr, volumeLabel: null),
      ]);
    });

    testWidgets('cannot flash a Drive that is too small for the Image', (
      tester,
    ) async {
      final small = stick.copyWith(sizeBytes: gib);
      await pump(tester, drives: [small]);

      await tester.tap(findSemantics(driveTile(small.id)));
      await tester.pumpAndSettle();

      expect(flashPressed(tester), isNull);
    });

    testWidgets('forgets a chosen Drive that is unplugged', (tester) async {
      await pump(tester);
      await tester.tap(findSemantics(driveTile(stick.id)));
      await tester.pumpAndSettle();

      await pump(tester, drives: const []);

      expect(flashPressed(tester), isNull);
    });

    testWidgets('cannot flash while the Customization is not valid', (
      tester,
    ) async {
      image = image.copyWith(kind: ImageKind.windowsInstaller);
      await pump(tester, customizationValid: false);

      await tester.tap(findSemantics(driveTile(stick.id)));
      await tester.pumpAndSettle();

      expect(flashPressed(tester), isNull);
    });

    testWidgets('hands a Windows installer its Advanced options', (
      tester,
    ) async {
      image = image.copyWith(
        kind: ImageKind.windowsInstaller,
        volumeLabel: 'WIN11',
      );
      await pump(tester);
      await tester.tap(findSemantics(driveTile(stick.id)));
      await tester.pumpAndSettle();

      await tester.tap(find.byType(FilledButton));
      await tester.pumpAndSettle();

      expect(flashed, [
        (
          drive: stick,
          partitionScheme: PartitionScheme.mbr,
          volumeLabel: 'WIN11',
        ),
      ]);
    });

    testWidgets('cannot flash a Windows installer with a label FAT32 refuses', (
      tester,
    ) async {
      image = image.copyWith(kind: ImageKind.windowsInstaller);
      await pump(tester);
      await tester.tap(findSemantics(driveTile(stick.id)));
      await tester.tap(find.text('Advanced'));
      await tester.pumpAndSettle();

      await tester.enterText(
        find.descendant(
          of: findSemantics(volumeLabelField),
          matching: find.byType(TextBox),
        ),
        'a label that is far too long',
      );
      await tester.pumpAndSettle();

      expect(flashPressed(tester), isNull);
    });
  });
}
