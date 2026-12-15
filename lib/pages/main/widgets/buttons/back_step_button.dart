import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// Goes back to the step before the one on screen.
class BackStepButton extends StatelessWidget {
  final GestureTapCallback? onPressed;

  const BackStepButton({super.key, this.onPressed});

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: stepBackButton,
    button: true,
    child: Button(
      onPressed: onPressed,
      child: Text(context.l10n?.step_back_button ?? 'step_back_button'),
    ),
  );
}
