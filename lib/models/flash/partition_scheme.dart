import 'package:flutter/widgets.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// The partition table an `Extract` Flash writes. MBR boots on BIOS and UEFI computers, GPT
/// on UEFI ones only.
enum PartitionScheme { mbr, gpt }

extension PartitionSchemeLocalizations on PartitionScheme {
  String localizedString(BuildContext context) => switch (this) {
    PartitionScheme.mbr =>
      context.l10n?.flash_partition_scheme_mbr ?? 'flash_partition_scheme_mbr',
    PartitionScheme.gpt =>
      context.l10n?.flash_partition_scheme_gpt ?? 'flash_partition_scheme_gpt',
  };
}
