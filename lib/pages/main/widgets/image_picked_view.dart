import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/widgets/image_summary.dart';
import 'package:fluoro/pages/main/widgets/step_navigation.dart';

/// The Image step once an Image is chosen: what it is, a way to change it, and "Next".
class ImagePickedView extends StatelessWidget {
  final Image image;
  final GestureTapCallback? onChangeImage;
  final GestureTapCallback? onNext;

  const ImagePickedView({
    super.key,
    required this.image,
    this.onChangeImage,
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
            children: [ImageSummary(image: image, onChange: onChangeImage)],
          ),
        ),
      ),
      StepNavigation(showBack: false, onNext: onNext),
    ],
  );
}
