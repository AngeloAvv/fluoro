import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/pages/main/widgets/customization_step.dart';
import 'package:fluoro/pages/main/widgets/image_summary.dart';
import 'package:fluoro/pages/main/widgets/step_navigation.dart';

/// The Customization step of a Windows installer: the Image it applies to, the options, and
/// "Back" and "Next". "Next" waits for a Customization Fluoro can apply.
class CustomizationView extends StatelessWidget {
  final Image image;
  final Customization customization;
  final RegionalSettings? regionalSettings;
  final ValueChanged<Customization>? onCustomizationChanged;
  final GestureTapCallback? onBack;
  final GestureTapCallback? onNext;

  const CustomizationView({
    super.key,
    required this.image,
    required this.customization,
    this.regionalSettings,
    this.onCustomizationChanged,
    this.onBack,
    this.onNext,
  });

  @override
  Widget build(BuildContext context) => Column(
    spacing: AppSpacing.md,
    children: [
      Expanded(
        child: SingleChildScrollView(
          child: Column(
            spacing: AppSpacing.md,
            children: [
              ImageSummary(image: image),
              CustomizationStep(
                customization: customization,
                regionalSettings: regionalSettings,
                onChanged: onCustomizationChanged,
              ),
            ],
          ),
        ),
      ),
      StepNavigation(
        onBack: onBack,
        onNext: customization.isValid ? onNext : null,
      ),
    ],
  );
}
