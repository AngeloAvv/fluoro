import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';

/// The Flash was cancelled: the Drive is left unusable, Fluoro does nothing to it, and the
/// user can go back to choose a Drive again.
class FlashCancelledView extends StatelessWidget {
  final GestureTapCallback? onBack;

  const FlashCancelledView({super.key, this.onBack});

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: flashCancelledView,
    child: Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        spacing: AppSpacing.md,
        children: [
          const Icon(FluentIcons.warning, size: AppSpacing.iconLarge),
          Text(
            context.l10n?.flash_cancelled_title ?? 'flash_cancelled_title',
            style: context.theme.typography.subtitle,
          ),
          Text(
            context.l10n?.flash_cancelled_message ?? 'flash_cancelled_message',
            textAlign: TextAlign.center,
          ),
          Semantics(
            identifier: flashBackButton,
            button: true,
            child: Button(
              onPressed: onBack,
              child: Text(context.l10n?.flash_error_back ?? 'flash_error_back'),
            ),
          ),
        ],
      ),
    ),
  );
}
