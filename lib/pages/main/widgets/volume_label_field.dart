import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/models/flash/volume_label_error.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';
import 'package:fluoro/features/theme/extensions/fluoro_colors_extension.dart';

/// The volume label of a Windows installer Drive, prefilled with [initialValue] and edited
/// freely; [error] says why FAT32 would not accept what was typed.
class VolumeLabelField extends StatefulWidget {
  final String initialValue;
  final VolumeLabelError? error;
  final ValueChanged<String>? onChanged;

  const VolumeLabelField({
    super.key,
    required this.initialValue,
    this.error,
    this.onChanged,
  });

  @override
  State<VolumeLabelField> createState() => _VolumeLabelFieldState();
}

class _VolumeLabelFieldState extends State<VolumeLabelField> {
  late final TextEditingController _controller = TextEditingController(
    text: widget.initialValue,
  );

  @override
  void dispose() {
    _controller.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: volumeLabelField,
    child: InfoLabel(
      label:
          context.l10n?.flash_options_volume_label ??
          'flash_options_volume_label',
      child: Column(
        spacing: AppSpacing.xxs,
        crossAxisAlignment: CrossAxisAlignment.start,
        children: [
          TextBox(controller: _controller, onChanged: widget.onChanged),
          if (widget.error != null)
            Text(
              widget.error!.localizedString(context),
              style: context.theme.typography.caption?.copyWith(
                color: context.fluoroColors.fieldError,
              ),
            ),
        ],
      ),
    ),
  );
}
