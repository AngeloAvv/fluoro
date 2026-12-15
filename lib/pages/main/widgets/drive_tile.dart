import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// One Drive of the Drive step: name, size and path, with why it cannot be chosen.
class DriveTile extends StatelessWidget {
  final Drive drive;
  final Image image;
  final bool selected;
  final GestureTapCallback? onTap;

  const DriveTile(
    this.drive, {
    super.key,
    required this.image,
    required this.selected,
    this.onTap,
  });

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: driveTile(drive.id),
        child: ListTile.selectable(
          selected: selected,
          onPressed: drive.isSelectableFor(image) ? onTap : null,
          leading: const Icon(FluentIcons.usb),
          title: Text(drive.name),
          subtitle: Text(
            [
              drive.formattedSize,
              drive.devicePath,
              if (drive.system)
                context.l10n?.drive_tag_system ?? 'drive_tag_system',
              if (!drive.system && drive.isTooSmallFor(image))
                context.l10n?.drive_tag_too_small ?? 'drive_tag_too_small',
            ].join(' · '),
          ),
        ),
      );
}
