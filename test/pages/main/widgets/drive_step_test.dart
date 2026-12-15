import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/drive_step.dart';
import 'package:fluoro/pages/main/widgets/drive_tile.dart';

import '../../../fixtures/models/drive/drive_fixture_factory.dart';
import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/utils.dart';

void main() {
  const gib = 1024 * 1024 * 1024;

  group('DriveStep', () {
    late Image image;
    late Drive stick;
    late Drive internal;
    late Drive system;

    setUp(() {
      image = ImageFixture.factory().makeSingle().copyWith(sizeBytes: 4 * gib);
      stick = DriveFixture.factory().makeSingle().copyWith(sizeBytes: 16 * gib);
      internal = DriveFixture.factory()
          .makeSingle()
          .copyWith(removable: false, usb: false, sizeBytes: 512 * gib);
      system = DriveFixture.factory().makeSingle().copyWith(
            removable: false,
            usb: false,
            system: true,
            sizeBytes: 512 * gib,
          );
    });

    Future<void> pumpStep(
      WidgetTester tester,
      List<Drive> drives, {
      String? selectedId,
      bool showAll = false,
      ValueChanged<Drive>? onSelected,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: DriveStep(
            image: image,
            drives: drives,
            selectedId: selectedId,
            showAll: showAll,
            onSelected: onSelected,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifiers', (tester) async {
      await pumpStep(tester, [stick]);

      expect(findSemantics(driveStep), findsOneWidget);
      expect(findSemantics(driveList), findsOneWidget);
      expect(findSemantics(driveAdvancedPanel), findsOneWidget);
    });

    testWidgets('lists removable and USB Drives only by default', (tester) async {
      await pumpStep(tester, [stick, internal, system]);

      expect(find.byType(DriveTile), findsOneWidget);
      expect(findSemantics(driveTile(stick.id)), findsOneWidget);
    });

    testWidgets('lists internal disks and the system disk with Show all drives',
        (tester) async {
      await pumpStep(tester, [stick, internal, system], showAll: true);

      expect(find.byType(DriveTile), findsNWidgets(3));
    });

    testWidgets('keeps the Advanced panel collapsed', (tester) async {
      await pumpStep(tester, [stick]);

      expect(find.byType(ToggleSwitch).hitTestable(), findsNothing);
    });

    testWidgets('invites the user to plug a Drive in when none is shown',
        (tester) async {
      await pumpStep(tester, [internal]);

      expect(findSemantics(driveEmptyView), findsOneWidget);
      expect(find.byType(DriveTile), findsNothing);
    });

    testWidgets('reports the Drive that is tapped', (tester) async {
      Drive? selected;
      await pumpStep(tester, [stick], onSelected: (drive) => selected = drive);

      await tester.tap(find.byType(DriveTile));
      await tester.pumpAndSettle();

      expect(selected, stick);
    });

    testWidgets('cannot choose the system disk', (tester) async {
      Drive? selected;
      await pumpStep(
        tester,
        [system],
        showAll: true,
        onSelected: (drive) => selected = drive,
      );

      await tester.tap(find.byType(DriveTile));
      await tester.pumpAndSettle();

      expect(selected, isNull);
    });

    testWidgets('cannot choose a Drive smaller than the Image', (tester) async {
      final tiny = stick.copyWith(sizeBytes: 1 * gib);
      Drive? selected;
      await pumpStep(tester, [tiny], onSelected: (drive) => selected = drive);

      await tester.tap(find.byType(DriveTile));
      await tester.pumpAndSettle();

      expect(selected, isNull);
      expect(find.textContaining('Too small for this Image'), findsOneWidget);
    });

    testWidgets('warns when the chosen Drive is larger than 128 GB',
        (tester) async {
      final large = stick.copyWith(sizeBytes: 256 * gib);

      await pumpStep(tester, [large], selectedId: large.id);

      expect(findSemantics(largeDriveWarning), findsOneWidget);
    });

    testWidgets('does not warn for a Drive of 128 GB or less', (tester) async {
      await pumpStep(tester, [stick], selectedId: stick.id);

      expect(findSemantics(largeDriveWarning), findsNothing);
    });

    testWidgets('does not warn before a Drive is chosen', (tester) async {
      final large = stick.copyWith(sizeBytes: 256 * gib);

      await pumpStep(tester, [large]);

      expect(findSemantics(largeDriveWarning), findsNothing);
    });

    group('Advanced options of a Windows installer', () {
      Future<void> openAdvanced(WidgetTester tester) async {
        await tester.tap(find.text('Advanced'));
        await tester.pumpAndSettle();
      }

      testWidgets('offers the partition scheme and the label for a Windows installer',
          (tester) async {
        image = image.copyWith(kind: ImageKind.windowsInstaller);
        await pumpStep(tester, [stick]);

        await openAdvanced(tester);

        expect(findSemantics(extractOptions), findsOneWidget);
        expect(find.text('MBR (BIOS and UEFI)'), findsOneWidget);
      });

      testWidgets('does not offer them for a Raw Flash', (tester) async {
        for (final kind in [ImageKind.hybridLinux, ImageKind.unknown]) {
          image = image.copyWith(kind: kind);
          await pumpStep(tester, [stick]);

          await openAdvanced(tester);

          expect(findSemantics(extractOptions), findsNothing, reason: '$kind');
          expect(find.text('Partition scheme'), findsNothing, reason: '$kind');
        }
      });
    });
  });
}
