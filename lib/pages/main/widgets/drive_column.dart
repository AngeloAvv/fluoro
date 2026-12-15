import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:collection/collection.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/models/flash/volume_label.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/widgets/drive_step.dart';
import 'package:fluoro/pages/main/widgets/flash_actions.dart';

/// What the user chose in the Drive step when pressing Flash: the Drive and, for a Windows
/// installer, the Advanced options (`volumeLabel` is null for any other Image).
typedef DriveSelection = ({
  Drive drive,
  PartitionScheme partitionScheme,
  String? volumeLabel,
});

/// The Drive step and the Flash button below it, for the Drives listed.
///
/// The choice of a Drive, "Show all drives" and the Advanced options are the memory of this
/// widget alone: they are visual state, and they start afresh whenever the widget is built
/// anew (another Image, "Flash another"). The Drive chosen is looked up in the latest list on
/// every build, so a Drive that is unplugged, or that is now too small, is no longer chosen.
class DriveColumn extends StatefulWidget {
  final Image image;
  final List<Drive> drives;

  /// Whether the Customization of the Image is in a state a Flash can start from.
  final bool customizationValid;
  final bool verify;
  final ValueChanged<bool>? onVerifyChanged;
  final ValueChanged<DriveSelection>? onFlash;

  const DriveColumn({
    super.key,
    required this.image,
    required this.drives,
    required this.customizationValid,
    required this.verify,
    this.onVerifyChanged,
    this.onFlash,
  });

  @override
  State<DriveColumn> createState() => _DriveColumnState();
}

class _DriveColumnState extends State<DriveColumn> {
  String? _selectedId;
  bool _showAll = false;
  PartitionScheme _partitionScheme = PartitionScheme.mbr;
  String? _editedLabel;

  VolumeLabel get _volumeLabel =>
      _editedLabel?.let(VolumeLabel.new) ?? widget.image.suggestedVolumeLabel;

  Drive? get _selectedDrive => widget.drives.firstWhereOrNull(
    (drive) => drive.id == _selectedId && drive.isSelectableFor(widget.image),
  );

  GestureTapCallback? get _onFlash {
    final drive = _selectedDrive;
    final image = widget.image;
    if (drive == null ||
        (image.hasCustomization && !widget.customizationValid) ||
        (!image.isRaw && !_volumeLabel.isValid)) {
      return null;
    }

    return () => widget.onFlash?.call((
      drive: drive,
      partitionScheme: image.isRaw ? PartitionScheme.mbr : _partitionScheme,
      volumeLabel: image.isRaw ? null : _volumeLabel.value,
    ));
  }

  @override
  Widget build(BuildContext context) => Column(
    spacing: AppSpacing.md,
    children: [
      Expanded(
        child: DriveStep(
          image: widget.image,
          drives: widget.drives,
          selectedId: _selectedId,
          showAll: _showAll,
          partitionScheme: _partitionScheme,
          volumeLabel: _volumeLabel.value,
          volumeLabelError: _volumeLabel.error,
          onSelected: (drive) => setState(() => _selectedId = drive.id),
          onShowAllChanged: (value) => setState(() => _showAll = value),
          onPartitionSchemeChanged: (scheme) =>
              setState(() => _partitionScheme = scheme),
          onVolumeLabelChanged: (text) => setState(() => _editedLabel = text),
        ),
      ),
      FlashActions(
        image: widget.image,
        verify: widget.verify,
        onVerifyChanged: widget.onVerifyChanged,
        onFlash: _onFlash,
      ),
    ],
  );
}
