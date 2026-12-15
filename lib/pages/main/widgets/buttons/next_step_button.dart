import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// Moves on to the next step. It is disabled without a callback, while the step on screen is
/// not in a state to leave.
class NextStepButton extends StatelessWidget {
  final GestureTapCallback? onPressed;

  const NextStepButton({super.key, this.onPressed});

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: stepNextButton,
    button: true,
    child: FilledButton(
      onPressed: onPressed,
      child: Text(context.l10n?.step_next_button ?? 'step_next_button'),
    ),
  );
}
