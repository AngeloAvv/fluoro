import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';

/// Why the Flash failed, with a way back to the Drive step.
class FlashErrorView extends StatelessWidget {
  final LocalizedError error;
  final GestureTapCallback? onBack;

  const FlashErrorView({super.key, required this.error, this.onBack});

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: flashErrorView,
    child: Center(
      child: Column(
        mainAxisSize: MainAxisSize.min,
        spacing: AppSpacing.md,
        children: [
          const Icon(FluentIcons.error_badge, size: AppSpacing.iconLarge),
          Text(
            context.l10n?.flash_error_title ?? 'flash_error_title',
            style: context.theme.typography.subtitle,
          ),
          Text(
            error.localizedString(context) ??
                context.l10n?.error_generic ??
                'error_generic',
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
