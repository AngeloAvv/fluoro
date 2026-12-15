import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/step_indicator.dart';
import 'package:fluoro/features/theme/spacing.dart';

/// The steps of the flow, in order.
enum FlowStep { image, customization, drive, flash }

/// The horizontal Image → Customization → Drive → Flash flow. The Customization step only
/// exists for a Windows installer Image.
class StepFlow extends StatelessWidget {
  final bool showCustomization;
  final FlowStep activeStep;

  const StepFlow({
    super.key,
    required this.showCustomization,
    this.activeStep = FlowStep.image,
  });

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: stepFlow,
        child: Row(
          spacing: AppSpacing.xlg,
          mainAxisAlignment: MainAxisAlignment.center,
          children: [
            (FlowStep.image, context.l10n?.step_image ?? 'step_image'),
            if (showCustomization)
              (
                FlowStep.customization,
                context.l10n?.step_customization ?? 'step_customization',
              ),
            (FlowStep.drive, context.l10n?.step_drive ?? 'step_drive'),
            (FlowStep.flash, context.l10n?.step_flash ?? 'step_flash'),
          ]
              .indexed
              .map(
                (step) => StepIndicator(
                  number: step.$1 + 1,
                  label: step.$2.$2,
                  active: step.$2.$1 == activeStep,
                ),
              )
              .toList(growable: false),
        ),
      );
}
