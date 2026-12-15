import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';

/// The Drive step when the Drives could not be listed.
class DriveErrorView extends StatelessWidget {
  final LocalizedError error;
  final GestureTapCallback? onRetry;

  const DriveErrorView({super.key, required this.error, this.onRetry});

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: driveErrorView,
        child: Center(
          child: Column(
            spacing: AppSpacing.md,
            mainAxisSize: MainAxisSize.min,
            children: [
              InfoBar(
                title: Text(
                  error.localizedString(context) ??
                      context.l10n?.error_generic ??
                      'error_generic',
                ),
                severity: InfoBarSeverity.error,
              ),
              Semantics(
                identifier: retryDrivesButton,
                child: FilledButton(
                  onPressed: onRetry,
                  child: Text(
                    context.l10n?.drive_retry_button ?? 'drive_retry_button',
                  ),
                ),
              ),
            ],
          ),
        ),
      );
}
