import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';

/// The Drive is flashed and ejected; "Flash another" starts over with the same Image.
class FlashSuccessView extends StatelessWidget {
  final GestureTapCallback? onFlashAnother;

  const FlashSuccessView({super.key, this.onFlashAnother});

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: flashSuccessView,
    child: Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        spacing: AppSpacing.md,
        children: [
          const Icon(FluentIcons.completed_solid, size: AppSpacing.iconLarge),
          Text(
            context.l10n?.flash_success_title ?? 'flash_success_title',
            style: context.theme.typography.subtitle,
          ),
          Text(
            context.l10n?.flash_success_message ?? 'flash_success_message',
            textAlign: TextAlign.center,
          ),
          Semantics(
            identifier: flashAnotherButton,
            button: true,
            child: FilledButton(
              onPressed: onFlashAnother,
              child: Text(context.l10n?.flash_another ?? 'flash_another'),
            ),
          ),
        ],
      ),
    ),
  );
}
