import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/models/flash/volume_label_error.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/drive_advanced_panel.dart';
import 'package:fluoro/pages/main/widgets/drive_tile.dart';
import 'package:fluoro/pages/main/widgets/extract_options.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';

/// The Drive step: the removable and USB Drives to choose one from, a warning for a very
/// large one, and the Advanced panel: every other disk, and the options of a Windows
/// installer Flash (partition scheme, volume label).
class DriveStep extends StatelessWidget {
  final Image image;
  final List<Drive> drives;
  final String? selectedId;
  final bool showAll;
  final PartitionScheme partitionScheme;
  final String volumeLabel;
  final VolumeLabelError? volumeLabelError;
  final ValueChanged<Drive>? onSelected;
  final ValueChanged<bool>? onShowAllChanged;
  final ValueChanged<PartitionScheme>? onPartitionSchemeChanged;
  final ValueChanged<String>? onVolumeLabelChanged;

  const DriveStep({
    super.key,
    required this.image,
    required this.drives,
    required this.selectedId,
    required this.showAll,
    this.partitionScheme = PartitionScheme.mbr,
    this.volumeLabel = '',
    this.volumeLabelError,
    this.onSelected,
    this.onShowAllChanged,
    this.onPartitionSchemeChanged,
    this.onVolumeLabelChanged,
  });

  @override
  Widget build(BuildContext context) {
    final visible = drives
        .where((drive) => showAll || (drive.isExternal && !drive.system))
        .toList(growable: false);

    return Semantics(
      identifier: driveStep,
      child: Column(
        spacing: AppSpacing.md,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          Text(
            context.l10n?.drive_step_title ?? 'drive_step_title',
            style: context.theme.typography.subtitle,
          ),
          Expanded(
            child: visible.isEmpty
                ? Semantics(
                    identifier: driveEmptyView,
                    child: Center(
                      child: Text(
                        context.l10n?.drive_none ?? 'drive_none',
                        textAlign: TextAlign.center,
                      ),
                    ),
                  )
                : Semantics(
                    identifier: driveList,
                    child: ListView(
                      children: visible
                          .map(
                            (drive) => DriveTile(
                              drive,
                              image: image,
                              selected: drive.id == selectedId &&
                                  drive.isSelectableFor(image),
                              onTap: () => onSelected?.call(drive),
                            ),
                          )
                          .toList(growable: false),
                    ),
                  ),
          ),
          if (visible.any(
            (drive) =>
                drive.id == selectedId &&
                drive.isSelectableFor(image) &&
                drive.isLarge,
          ))
            Semantics(
              identifier: largeDriveWarning,
              child: InfoBar(
                title: Text(
                  context.l10n?.drive_large_warning ?? 'drive_large_warning',
                ),
                severity: InfoBarSeverity.warning,
              ),
            ),
          DriveAdvancedPanel(
            showAll: showAll,
            onShowAllChanged: onShowAllChanged,
            extractOptions: image.isRaw
                ? null
                : ExtractOptions(
                    key: ValueKey(image.path),
                    partitionScheme: partitionScheme,
                    volumeLabel: volumeLabel,
                    volumeLabelError: volumeLabelError,
                    onPartitionSchemeChanged: onPartitionSchemeChanged,
                    onVolumeLabelChanged: onVolumeLabelChanged,
                  ),
          ),
        ],
      ),
    );
  }
}
