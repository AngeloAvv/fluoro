import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// Asks to confirm the cancellation of a Flash, warning that it leaves the Drive unusable.
class StopFlashDialog extends StatelessWidget {
  final GestureTapCallback? onConfirmed;
  final GestureTapCallback? onDismissed;

  const StopFlashDialog({super.key, this.onConfirmed, this.onDismissed});

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: stopFlashDialog,
    child: ContentDialog(
      title: Text(
        context.l10n?.flash_stop_confirm_title ?? 'flash_stop_confirm_title',
      ),
      content: Text(
        context.l10n?.flash_stop_confirm_message ??
            'flash_stop_confirm_message',
      ),
      actions: [
        Semantics(
          identifier: keepFlashingButton,
          button: true,
          child: FilledButton(
            onPressed: () =>
                Navigator.of(context)
                    .maybePop()
                    .then((_) => onDismissed?.call()),
            child: Text(
              context.l10n?.flash_stop_confirm_keep ??
                  'flash_stop_confirm_keep',
            ),
          ),
        ),
        Semantics(
          identifier: confirmStopFlashButton,
          button: true,
          child: Button(
            onPressed: () =>
                Navigator.of(context)
                    .maybePop()
                    .then((_) => onConfirmed?.call()),
            child: Text(
              context.l10n?.flash_stop_confirm_action ??
                  'flash_stop_confirm_action',
            ),
          ),
        ),
      ],
    ),
  );
}
