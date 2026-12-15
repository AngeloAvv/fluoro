import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';

/// Warns that every byte on the Drive is about to be erased, before anything is written.
///
/// An Image Fluoro does not recognize also needs an explicit acknowledgement: the action
/// stays disabled until the user ticks the checkbox.
class FlashConfirmationDialog extends StatefulWidget {
  final Image image;
  final Drive drive;
  final GestureTapCallback? onConfirmed;
  final GestureTapCallback? onDismissed;

  const FlashConfirmationDialog({
    super.key,
    required this.image,
    required this.drive,
    this.onConfirmed,
    this.onDismissed,
  });

  @override
  State<FlashConfirmationDialog> createState() =>
      _FlashConfirmationDialogState();
}

class _FlashConfirmationDialogState extends State<FlashConfirmationDialog> {
  bool _acknowledged = false;

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: flashConfirmationDialog,
    child: ContentDialog(
      title: Text(context.l10n?.flash_confirm_title ?? 'flash_confirm_title'),
      content: Column(
        mainAxisSize: MainAxisSize.min,
        crossAxisAlignment: CrossAxisAlignment.start,
        spacing: AppSpacing.sm,
        children: [
          Text(
            context.l10n?.flash_confirm_message(
                  widget.drive.name,
                  widget.image.name,
                ) ??
                'flash_confirm_message',
          ),
          if (widget.image.needsConfirmation)
            Text(
              context.l10n?.flash_confirm_unknown_warning(widget.image.name) ??
                  'flash_confirm_unknown_warning',
            ),
          if (widget.image.needsConfirmation)
            Semantics(
              identifier: confirmUnknownImageCheckbox,
              child: Checkbox(
                checked: _acknowledged,
                onChanged: (value) =>
                    setState(() => _acknowledged = value ?? false),
                content: ConstrainedBox(
                  constraints: const BoxConstraints(maxWidth: AppSpacing.dialogLabelMaxWidth),
                  child: Text(
                    context.l10n?.flash_confirm_unknown_checkbox ??
                        'flash_confirm_unknown_checkbox',
                  ),
                ),
              ),
            ),
        ],
      ),
      actions: [
        Semantics(
          identifier: cancelFlashButton,
          button: true,
          child: Button(
            onPressed: () => Navigator.of(
              context,
            ).maybePop().then((_) => widget.onDismissed?.call()),
            child: Text(
              context.l10n?.flash_confirm_cancel ?? 'flash_confirm_cancel',
            ),
          ),
        ),
        Semantics(
          identifier: confirmFlashButton,
          button: true,
          child: FilledButton(
            onPressed: widget.image.needsConfirmation && !_acknowledged
                ? null
                : () => Navigator.of(
                    context,
                  ).maybePop().then((_) => widget.onConfirmed?.call()),
            child: Text(
              context.l10n?.flash_confirm_action ?? 'flash_confirm_action',
            ),
          ),
        ),
      ],
    ),
  );
}
