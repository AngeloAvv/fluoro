import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/drive_tile.dart';

import '../../../fixtures/models/drive/drive_fixture_factory.dart';
import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/utils.dart';

void main() {
  const gib = 1024 * 1024 * 1024;

  group('DriveTile', () {
    late Drive drive;
    late Image image;

    setUp(() {
      drive = DriveFixture.factory().makeSingle().copyWith(
            name: 'Kingston DataTraveler',
            sizeBytes: 16 * gib,
            devicePath: '/dev/sdb',
          );
      image = ImageFixture.factory().makeSingle().copyWith(sizeBytes: 4 * gib);
    });

    Future<void> pumpTile(
      WidgetTester tester, {
      GestureTapCallback? onTap,
      bool selected = false,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: DriveTile(drive, image: image, selected: selected, onTap: onTap),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifier', (tester) async {
      await pumpTile(tester);

      expect(findSemantics(driveTile(drive.id)), findsOneWidget);
    });

    testWidgets('shows the name, size and device path', (tester) async {
      await pumpTile(tester);

      expect(find.text('Kingston DataTraveler'), findsOneWidget);
      expect(find.text('16.0 GB · /dev/sdb'), findsOneWidget);
    });

    testWidgets('forwards the tap to onTap', (tester) async {
      var taps = 0;
      await pumpTile(tester, onTap: () => taps++);

      await tester.tap(find.text('Kingston DataTraveler'));
      await tester.pumpAndSettle();

      expect(taps, 1);
    });

    testWidgets('marks a Drive smaller than the Image and ignores taps',
        (tester) async {
      drive = drive.copyWith(sizeBytes: 2 * gib);
      var taps = 0;
      await pumpTile(tester, onTap: () => taps++);

      await tester.tap(find.text('Kingston DataTraveler'));
      await tester.pumpAndSettle();

      expect(find.textContaining('Too small for this Image'), findsOneWidget);
      expect(taps, 0);
    });

    testWidgets('marks the system disk and ignores taps', (tester) async {
      drive = drive.copyWith(system: true);
      var taps = 0;
      await pumpTile(tester, onTap: () => taps++);

      await tester.tap(find.text('Kingston DataTraveler'));
      await tester.pumpAndSettle();

      expect(find.textContaining('System disk'), findsOneWidget);
      expect(taps, 0);
    });
  });
}
