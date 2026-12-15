import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/widgets/customization_recap.dart';
import 'package:fluoro/pages/main/widgets/image_summary.dart';
import 'package:fluoro/pages/main/widgets/step_navigation.dart';

/// The left of the Drive step: the Image, for a Windows installer a recap of its Customization,
/// and "Back".
class ImageRecapColumn extends StatelessWidget {
  final Image image;
  final Customization customization;
  final bool regionalSettingsOffered;
  final GestureTapCallback? onBack;

  const ImageRecapColumn({
    super.key,
    required this.image,
    required this.customization,
    this.regionalSettingsOffered = false,
    this.onBack,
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
              if (image.hasCustomization)
                CustomizationRecap(
                  customization: customization,
                  regionalSettingsOffered: regionalSettingsOffered,
                ),
            ],
          ),
        ),
      ),
      StepNavigation(showNext: false, onBack: onBack),
    ],
  );
}
