import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/partition_scheme_selector.dart';

import '../../../utils/utils.dart';

void main() {
  group('PartitionSchemeSelector', () {
    Future<void> pumpSelector(
      WidgetTester tester, {
      PartitionScheme value = PartitionScheme.mbr,
      ValueChanged<PartitionScheme>? onChanged,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: PartitionSchemeSelector(value: value, onChanged: onChanged),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifier and its label', (
      tester,
    ) async {
      await pumpSelector(tester);

      expect(findSemantics(partitionSchemeSelector), findsOneWidget);
      expect(find.text('Partition scheme'), findsOneWidget);
    });

    testWidgets('shows the chosen scheme', (tester) async {
      await pumpSelector(tester, value: PartitionScheme.gpt);

      expect(find.text('GPT (UEFI only)'), findsOneWidget);
      expect(find.text('MBR (BIOS and UEFI)'), findsNothing);
    });

    testWidgets('offers MBR and GPT', (tester) async {
      await pumpSelector(tester, onChanged: (_) {});

      await tester.tap(find.byType(ComboBox<PartitionScheme>));
      await tester.pumpAndSettle();

      expect(find.text('MBR (BIOS and UEFI)'), findsWidgets);
      expect(find.text('GPT (UEFI only)'), findsOneWidget);
    });

    testWidgets('forwards the scheme that is picked', (tester) async {
      final schemes = <PartitionScheme>[];
      await pumpSelector(tester, onChanged: schemes.add);

      await tester.tap(find.byType(ComboBox<PartitionScheme>));
      await tester.pumpAndSettle();
      await tester.tap(find.text('GPT (UEFI only)'));
      await tester.pumpAndSettle();

      expect(schemes, [PartitionScheme.gpt]);
    });
  });
}
