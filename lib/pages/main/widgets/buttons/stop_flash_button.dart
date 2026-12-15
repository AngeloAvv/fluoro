import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// Cancels the running Flash. Disabled, and worded as in progress, once the core was asked
/// to stop and has not yet.
class StopFlashButton extends StatelessWidget {
  final bool stopping;
  final GestureTapCallback? onPressed;

  const StopFlashButton({super.key, this.stopping = false, this.onPressed});

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: stopFlashButton,
    button: true,
    child: Button(
      onPressed: stopping ? null : onPressed,
      child: Text(
        stopping
            ? context.l10n?.flash_stopping ?? 'flash_stopping'
            : context.l10n?.flash_stop ?? 'flash_stop',
      ),
    ),
  );
}
