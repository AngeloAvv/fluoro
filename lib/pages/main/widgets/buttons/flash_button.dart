import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// The single Flash button, enabled once an Image and a Drive are chosen.
class FlashButton extends StatelessWidget {
  final GestureTapCallback? onPressed;

  const FlashButton({super.key, this.onPressed});

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: flashButton,
    button: true,
    child: FilledButton(
      onPressed: onPressed,
      child: Text(context.l10n?.flash_button ?? 'flash_button'),
    ),
  );
}
