import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/models/flash/volume_label_error.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/extract_options.dart';
import 'package:fluoro/pages/main/widgets/partition_scheme_selector.dart';
import 'package:fluoro/pages/main/widgets/volume_label_field.dart';

import '../../../utils/utils.dart';

void main() {
  group('ExtractOptions', () {
    Future<void> pumpOptions(
      WidgetTester tester, {
      PartitionScheme partitionScheme = PartitionScheme.mbr,
      String volumeLabel = 'WINDOWS',
      VolumeLabelError? volumeLabelError,
      ValueChanged<PartitionScheme>? onPartitionSchemeChanged,
      ValueChanged<String>? onVolumeLabelChanged,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: ExtractOptions(
            partitionScheme: partitionScheme,
            volumeLabel: volumeLabel,
            volumeLabelError: volumeLabelError,
            onPartitionSchemeChanged: onPartitionSchemeChanged,
            onVolumeLabelChanged: onVolumeLabelChanged,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifier', (tester) async {
      await pumpOptions(tester);

      expect(findSemantics(extractOptions), findsOneWidget);
    });

    testWidgets('shows the partition scheme and the prefilled label', (
      tester,
    ) async {
      await pumpOptions(
        tester,
        partitionScheme: PartitionScheme.gpt,
        volumeLabel: 'CCCOMA_X64F',
      );

      expect(
        tester
            .widget<PartitionSchemeSelector>(
              find.byType(PartitionSchemeSelector),
            )
            .value,
        PartitionScheme.gpt,
      );
      expect(
        tester
            .widget<VolumeLabelField>(find.byType(VolumeLabelField))
            .initialValue,
        'CCCOMA_X64F',
      );
    });

    testWidgets('passes the label error on to the field', (tester) async {
      await pumpOptions(tester, volumeLabelError: VolumeLabelError.empty);

      expect(find.text('Enter a label.'), findsOneWidget);
    });

    testWidgets('forwards a changed scheme and a changed label', (
      tester,
    ) async {
      final schemes = <PartitionScheme>[];
      final labels = <String>[];
      await pumpOptions(
        tester,
        onPartitionSchemeChanged: schemes.add,
        onVolumeLabelChanged: labels.add,
      );

      await tester.tap(find.byType(ComboBox<PartitionScheme>));
      await tester.pumpAndSettle();
      await tester.tap(find.text('GPT (UEFI only)'));
      await tester.pumpAndSettle();
      await tester.enterText(find.byType(TextBox), 'MY STICK');
      await tester.pumpAndSettle();

      expect(schemes, [PartitionScheme.gpt]);
      expect(labels, ['MY STICK']);
    });
  });
}
