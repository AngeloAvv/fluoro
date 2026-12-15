import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/flash/flash_phase.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/flash_progress_view.dart';

import '../../../utils/utils.dart';

void main() {
  Future<void> pumpView(WidgetTester tester, FlashProgress? progress) async {
    await tester.pumpWidget(
      TestApp(
        localizationsEnabled: true,
        home: FlashProgressView(progress: progress),
      ),
    );
    await tester.pump();
  }

  group('FlashProgressView', () {
    testWidgets('shows the Preparing phase, with no numbers, before the first report',
        (tester) async {
      await pumpView(tester, null);

      expect(findSemantics(flashProgressView), findsOneWidget);
      expect(
        find.text('Preparing the Drive… You may be asked for your password.'),
        findsOneWidget,
      );
      expect(find.textContaining('%'), findsNothing);
    });

    testWidgets('shows the phase, percentage, speed and time remaining while writing',
        (tester) async {
      await pumpView(
        tester,
        const FlashProgress(
          phase: FlashPhase.writing,
          bytesDone: 100 * 1024 * 1024,
          bytesTotal: 400 * 1024 * 1024,
          elapsed: Duration(seconds: 10),
        ),
      );

      expect(find.text('Writing the Image'), findsOneWidget);
      expect(find.text('25%'), findsOneWidget);
      expect(find.text('10.0 MB/s'), findsOneWidget);
      expect(find.text('0 min 30 s remaining'), findsOneWidget);
      expect(tester.widget<ProgressBar>(find.byType(ProgressBar)).value, 25);
    });

    testWidgets('shows Verification as its own phase with its progress',
        (tester) async {
      await pumpView(
        tester,
        const FlashProgress(
          phase: FlashPhase.verifying,
          bytesDone: 50 * 1024 * 1024,
          bytesTotal: 200 * 1024 * 1024,
          elapsed: Duration(seconds: 5),
        ),
      );

      expect(find.text('Verifying the Drive against the Image'), findsOneWidget);
      expect(find.text('25%'), findsOneWidget);
      expect(tester.widget<ProgressBar>(find.byType(ProgressBar)).value, 25);
    });

    testWidgets('names every phase of an Extract Flash', (tester) async {
      const labels = {
        FlashPhase.customizing: 'Customizing the Windows setup',
        FlashPhase.converting: 'Preparing Windows image',
        FlashPhase.partitioning: 'Writing the partition table',
        FlashPhase.formatting: 'Formatting the Drive',
        FlashPhase.copying: "Copying the Image's files",
        FlashPhase.splitting: 'Splitting the Windows image to fit the Drive',
      };
      for (final MapEntry(key: phase, value: label) in labels.entries) {
        await pumpView(tester, FlashProgress(phase: phase));

        expect(find.text(label), findsOneWidget, reason: '$phase');
      }
    });

    testWidgets('shows percentage and speed while copying the Image files',
        (tester) async {
      await pumpView(
        tester,
        const FlashProgress(
          phase: FlashPhase.copying,
          bytesDone: 50 * 1024 * 1024,
          bytesTotal: 200 * 1024 * 1024,
          elapsed: Duration(seconds: 5),
        ),
      );

      expect(find.text("Copying the Image's files"), findsOneWidget);
      expect(find.text('25%'), findsOneWidget);
      expect(find.text('10.0 MB/s'), findsOneWidget);
    });

    testWidgets('shows only the phase when it has no measurable length',
        (tester) async {
      await pumpView(tester, const FlashProgress(phase: FlashPhase.finishing));

      expect(find.text('Finishing up and ejecting the Drive'), findsOneWidget);
      expect(find.textContaining('%'), findsNothing);
    });

    testWidgets('offers to cancel the Flash, even before the first report',
        (tester) async {
      var stops = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: FlashProgressView(onStop: () => stops++),
        ),
      );
      await tester.pump();

      expect(findSemantics(stopFlashButton), findsOneWidget);
      await tester.tap(find.text('Cancel Flash'));
      await tester.pump(const Duration(milliseconds: 200));

      expect(stops, 1);
    });

    testWidgets('shows the cancellation as in progress once requested',
        (tester) async {
      var stops = 0;
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: FlashProgressView(stopping: true, onStop: () => stops++),
        ),
      );
      await tester.pump();

      await tester.tap(find.text('Cancelling…'));
      await tester.pump(const Duration(milliseconds: 200));

      expect(stops, 0);
    });
  });
}
