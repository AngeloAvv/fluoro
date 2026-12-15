import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/models/flash/volume_label_error.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/partition_scheme_selector.dart';
import 'package:fluoro/pages/main/widgets/volume_label_field.dart';
import 'package:fluoro/features/theme/spacing.dart';

/// The Advanced options of a Windows installer Flash (Write Mode `Extract`): the partition
/// scheme and the volume label.
class ExtractOptions extends StatelessWidget {
  final PartitionScheme partitionScheme;
  final String volumeLabel;
  final VolumeLabelError? volumeLabelError;
  final ValueChanged<PartitionScheme>? onPartitionSchemeChanged;
  final ValueChanged<String>? onVolumeLabelChanged;

  const ExtractOptions({
    super.key,
    required this.partitionScheme,
    required this.volumeLabel,
    this.volumeLabelError,
    this.onPartitionSchemeChanged,
    this.onVolumeLabelChanged,
  });

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: extractOptions,
    child: Column(
      spacing: AppSpacing.sm,
      crossAxisAlignment: CrossAxisAlignment.start,
      children: [
        PartitionSchemeSelector(
          value: partitionScheme,
          onChanged: onPartitionSchemeChanged,
        ),
        VolumeLabelField(
          initialValue: volumeLabel,
          error: volumeLabelError,
          onChanged: onVolumeLabelChanged,
        ),
      ],
    ),
  );
}
