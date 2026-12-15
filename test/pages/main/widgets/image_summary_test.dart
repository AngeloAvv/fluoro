import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_compression.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/image_summary.dart';

import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/utils.dart';

void main() {
  group('ImageSummary', () {
    late Image image;

    setUp(() {
      image = ImageFixture.factory().makeSingle().copyWith(
            path: '/home/me/win11.iso',
            kind: ImageKind.windowsInstaller,
            sizeBytes: 5 * 1024 * 1024 * 1024,
            volumeLabel: 'WIN11',
          );
    });

    testWidgets('exposes its semantics identifiers', (tester) async {
      await tester.pumpWidget(TestApp(home: ImageSummary(image: image)));

      expect(findSemantics(imageSummary), findsOneWidget);
      expect(findSemantics(changeImageButton), findsNothing);
    });

    testWidgets('offers Change Image only when it can be changed', (tester) async {
      await tester.pumpWidget(
        TestApp(home: ImageSummary(image: image, onChange: () {})),
      );

      expect(findSemantics(changeImageButton), findsOneWidget);
    });

    testWidgets('shows the name, size, kind and label of the Image',
        (tester) async {
      await tester.pumpWidget(
        TestApp(localizationsEnabled: true, home: ImageSummary(image: image)),
      );
      await tester.pumpAndSettle();

      expect(find.text('win11.iso'), findsOneWidget);
      expect(find.text('Size: 5.0 GB'), findsOneWidget);
      expect(find.text('Kind: Windows installer'), findsOneWidget);
      expect(find.text('Volume label: WIN11'), findsOneWidget);
    });

    testWidgets('omits the label when the Image has none', (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageSummary(image: image.copyWith(volumeLabel: null)),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.textContaining('Volume label'), findsNothing);
    });

    testWidgets('says a compressed Image can only be copied Raw', (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageSummary(
            image: image.copyWith(
              kind: ImageKind.hybridLinux,
              compression: ImageCompression.xz,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(findSemantics(imageRawOnlyNotice), findsOneWidget);
      expect(find.text('Compression: xz'), findsOneWidget);
      expect(find.textContaining('can only be copied Raw'), findsOneWidget);
      expect(find.text('Size: 5.0 GB'), findsOneWidget);
    });

    testWidgets('shows the compressed size when the size is not recorded',
        (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageSummary(
            image: image.copyWith(
              compression: ImageCompression.bzip2,
              sizeIsExact: false,
            ),
          ),
        ),
      );
      await tester.pumpAndSettle();

      expect(find.text('Compressed size: 5.0 GB'), findsOneWidget);
      expect(find.textContaining('Size: '), findsNothing);
      expect(findSemantics(imageSizeLowerBoundNotice), findsOneWidget);
    });

    testWidgets('does not warn about the size when it is exact', (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageSummary(image: image),
        ),
      );
      await tester.pumpAndSettle();

      expect(findSemantics(imageSizeLowerBoundNotice), findsNothing);
    });

    testWidgets('warns about an Image of unknown kind', (tester) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageSummary(image: image.copyWith(kind: ImageKind.unknown)),
        ),
      );
      await tester.pumpAndSettle();

      expect(findSemantics(imageUnknownNotice), findsOneWidget);
      expect(findSemantics(imageRawOnlyNotice), findsNothing);
    });

    testWidgets('has no notice for a recognized plain Image', (tester) async {
      await tester.pumpWidget(
        TestApp(localizationsEnabled: true, home: ImageSummary(image: image)),
      );
      await tester.pumpAndSettle();

      expect(findSemantics(imageUnknownNotice), findsNothing);
      expect(findSemantics(imageRawOnlyNotice), findsNothing);
      expect(find.textContaining('Compression'), findsNothing);
    });

    testWidgets('forwards the tap on Change Image to onChange', (tester) async {
      var changed = 0;

      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ImageSummary(image: image, onChange: () => changed++),
        ),
      );
      await tester.pumpAndSettle();
      await tester.tap(find.text('Change Image'));
      await tester.pumpAndSettle();

      expect(changed, 1);
    });
  });
}
