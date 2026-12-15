import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/drive_advanced_panel.dart';
import 'package:fluoro/pages/main/widgets/extract_options.dart';

import '../../../utils/utils.dart';

void main() {
  group('DriveAdvancedPanel', () {
    Future<void> pumpPanel(
      WidgetTester tester, {
      bool showAll = false,
      ValueChanged<bool>? onChanged,
      Widget? extractOptions,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: DriveAdvancedPanel(
            showAll: showAll,
            onShowAllChanged: onChanged,
            extractOptions: extractOptions,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifier', (tester) async {
      await pumpPanel(tester);

      expect(findSemantics(driveAdvancedPanel), findsOneWidget);
    });

    testWidgets('is collapsed by default', (tester) async {
      await pumpPanel(tester);

      expect(find.text('Advanced'), findsOneWidget);
      expect(find.byType(ToggleSwitch).hitTestable(), findsNothing);
    });

    testWidgets('reports the new value when Show all drives is toggled',
        (tester) async {
      bool? changed;
      await pumpPanel(tester, onChanged: (value) => changed = value);

      await tester.tap(find.text('Advanced'));
      await tester.pumpAndSettle();
      await tester.tap(find.byType(ToggleSwitch));
      await tester.pumpAndSettle();

      expect(changed, isTrue);
    });

    testWidgets('has no options of a Windows installer Flash by default',
        (tester) async {
      await pumpPanel(tester);
      await tester.tap(find.text('Advanced'));
      await tester.pumpAndSettle();

      expect(findSemantics(extractOptions), findsNothing);
    });

    testWidgets('shows the options of a Windows installer Flash once opened',
        (tester) async {
      await pumpPanel(
        tester,
        extractOptions: const ExtractOptions(
          partitionScheme: PartitionScheme.mbr,
          volumeLabel: 'WINDOWS',
        ),
      );
      expect(findSemantics(extractOptions).hitTestable(), findsNothing);

      await tester.tap(find.text('Advanced'));
      await tester.pumpAndSettle();

      expect(findSemantics(extractOptions), findsOneWidget);
      expect(find.text('Partition scheme'), findsOneWidget);
      expect(find.text('Volume label'), findsOneWidget);
    });
  });
}
