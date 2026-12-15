import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/buttons/back_step_button.dart';
import 'package:fluoro/pages/main/widgets/buttons/next_step_button.dart';

/// "Back" and "Next" under a step, as wide as the cards above them. A button is only there when
/// the step has somewhere to go; "Next" is disabled without [onNext].
class StepNavigation extends StatelessWidget {
  final bool showBack;
  final bool showNext;
  final GestureTapCallback? onBack;
  final GestureTapCallback? onNext;

  const StepNavigation({
    super.key,
    this.showBack = true,
    this.showNext = true,
    this.onBack,
    this.onNext,
  });

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: stepNavigation,
    child: Center(
      child: ConstrainedBox(
        constraints: const BoxConstraints(maxWidth: AppSpacing.cardMaxWidth),
        child: Row(
          spacing: AppSpacing.sm,
          mainAxisAlignment: MainAxisAlignment.end,
          children: [
            if (showBack) BackStepButton(onPressed: onBack),
            if (showNext) NextStepButton(onPressed: onNext),
          ],
        ),
      ),
    ),
  );
}
