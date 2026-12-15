import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// Chooses the partition table of a Windows installer Drive: MBR (the default) or GPT.
class PartitionSchemeSelector extends StatelessWidget {
  final PartitionScheme value;
  final ValueChanged<PartitionScheme>? onChanged;

  const PartitionSchemeSelector({
    super.key,
    required this.value,
    this.onChanged,
  });

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: partitionSchemeSelector,
    child: InfoLabel(
      label:
          context.l10n?.flash_options_partition_scheme ??
          'flash_options_partition_scheme',
      child: ComboBox<PartitionScheme>(
        value: value,
        items: PartitionScheme.values
            .map(
              (scheme) => ComboBoxItem<PartitionScheme>(
                value: scheme,
                child: Text(scheme.localizedString(context)),
              ),
            )
            .toList(growable: false),
        onChanged: onChanged?.let(
          (callback) => (PartitionScheme? scheme) {
            if (scheme != null) {
              callback(scheme);
            }
          },
        ),
      ),
    ),
  );
}
