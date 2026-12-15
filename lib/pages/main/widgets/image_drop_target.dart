import 'package:desktop_drop/desktop_drop.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/extensions/fluoro_colors_extension.dart';
import 'package:fluoro/features/theme/spacing.dart';

/// Lets the user drop an Image file anywhere on [child].
class ImageDropTarget extends StatefulWidget {
  final Widget child;
  final ValueChanged<String>? onDropped;

  const ImageDropTarget({super.key, required this.child, this.onDropped});

  @override
  State<ImageDropTarget> createState() => _ImageDropTargetState();
}

class _ImageDropTargetState extends State<ImageDropTarget> {
  bool _dragging = false;

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: imageDropTarget,
        child: DropTarget(
          onDragEntered: (_) => setState(() => _dragging = true),
          onDragExited: (_) => setState(() => _dragging = false),
          onDragDone: _onDragDone,
          child: DecoratedBox(
            decoration: BoxDecoration(
              border: Border.all(
                width: AppSpacing.dropTargetBorder,
                color: _dragging
                    ? context.fluoroColors.dropTargetActiveBorder
                    : context.fluoroColors.dropTargetIdleBorder,
              ),
            ),
            child: widget.child,
          ),
        ),
      );

  void _onDragDone(DropDoneDetails details) {
    setState(() => _dragging = false);

    final path = details.files.firstOrNull?.path;
    if (path != null) {
      widget.onDropped?.call(path);
    }
  }
}
