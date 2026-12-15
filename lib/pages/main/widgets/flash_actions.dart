import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/widgets/buttons/flash_button.dart';
import 'package:fluoro/pages/main/widgets/verify_after_flash_checkbox.dart';

/// The Verification option (a Raw Image only) beside the Flash button. The button is enabled
/// when [onFlash] is given.
class FlashActions extends StatelessWidget {
  final Image image;
  final bool verify;
  final ValueChanged<bool>? onVerifyChanged;
  final GestureTapCallback? onFlash;

  const FlashActions({
    super.key,
    required this.image,
    required this.verify,
    this.onVerifyChanged,
    this.onFlash,
  });

  @override
  Widget build(BuildContext context) => Wrap(
    alignment: WrapAlignment.end,
    crossAxisAlignment: WrapCrossAlignment.center,
    spacing: AppSpacing.lg,
    runSpacing: AppSpacing.sm,
    children: [
      if (image.isRaw)
        VerifyAfterFlashCheckbox(checked: verify, onChanged: onVerifyChanged),
      FlashButton(onPressed: onFlash),
    ],
  );
}
