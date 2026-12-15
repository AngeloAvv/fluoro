import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// "Verify after flashing": read the Drive back once the Image is written. Shown for Raw only.
class VerifyAfterFlashCheckbox extends StatelessWidget {
  final bool checked;
  final ValueChanged<bool>? onChanged;

  const VerifyAfterFlashCheckbox({
    super.key,
    required this.checked,
    this.onChanged,
  });

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: verifyAfterFlashCheckbox,
    child: Checkbox(
      checked: checked,
      onChanged: onChanged?.let(
        (callback) =>
            (bool? value) => callback(value ?? false),
      ),
      content: Text(
        context.l10n?.flash_verify_after_flashing ??
            'flash_verify_after_flashing',
      ),
    ),
  );
}
