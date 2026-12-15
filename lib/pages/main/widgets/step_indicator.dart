import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/fluoro_colors_extension.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';

/// One numbered step of the [StepFlow](step_flow.dart).
class StepIndicator extends StatelessWidget {
  final int number;
  final String label;
  final bool active;

  const StepIndicator({
    super.key,
    required this.number,
    required this.label,
    required this.active,
  });

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: stepIndicator,
        child: Row(
          spacing: AppSpacing.xs,
          mainAxisSize: MainAxisSize.min,
          children: [
            Container(
              width: AppSpacing.stepBadge,
              height: AppSpacing.stepBadge,
              alignment: Alignment.center,
              decoration: BoxDecoration(
                shape: BoxShape.circle,
                color: active
                    ? context.fluoroColors.stepActiveFill
                    : context.fluoroColors.stepInactiveFill,
              ),
              child: Text(
                '$number',
                style: context.theme.typography.bodyStrong?.copyWith(
                      color: active
                          ? context.fluoroColors.stepActiveLabel
                          : context.fluoroColors.stepInactiveLabel,
                    ),
              ),
            ),
            Text(
              label,
              style: active
                  ? context.theme.typography.bodyStrong
                  : context.theme.typography.body?.copyWith(
                        color: context.fluoroColors.stepInactiveLabel,
                      ),
            ),
          ],
        ),
      );
}
