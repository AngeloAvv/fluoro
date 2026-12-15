import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/models/flash/flash_phase.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/buttons/stop_flash_button.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';

/// A running Flash: the phase, then percentage, speed and time remaining while it writes.
/// [progress] is null until the core reports its first phase. The Flash can be cancelled
/// at any time through [onStop]; [stopping] is set while the core has not yet stopped.
class FlashProgressView extends StatelessWidget {
  final FlashProgress? progress;
  final bool stopping;
  final GestureTapCallback? onStop;

  const FlashProgressView({
    super.key,
    this.progress,
    this.stopping = false,
    this.onStop,
  });

  @override
  Widget build(BuildContext context) {
    final progress = this.progress;
    final speed = progress?.formattedSpeed;
    final minutes = progress?.remainingMinutes;
    final seconds = progress?.remainingSeconds;

    return Semantics(
      identifier: flashProgressView,
      child: Center(
        child: ConstrainedBox(
          constraints: const BoxConstraints(maxWidth: AppSpacing.progressMaxWidth),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            spacing: AppSpacing.md,
            crossAxisAlignment: CrossAxisAlignment.stretch,
            children: [
              Text(
                (progress?.phase ?? FlashPhase.preparing).localizedString(
                  context,
                ),
                style: context.theme.typography.subtitle,
              ),
              ProgressBar(
                value: progress == null || progress.isIndeterminate
                    ? null
                    : progress.percent.toDouble(),
              ),
              if (progress != null && !progress.isIndeterminate)
                Row(
                  spacing: AppSpacing.md,
                  mainAxisAlignment: MainAxisAlignment.spaceBetween,
                  children: [
                    Text(
                      context.l10n?.flash_percent(progress.percent) ??
                          'flash_percent',
                    ),
                    if (speed != null)
                      Text(context.l10n?.flash_speed(speed) ?? 'flash_speed'),
                    if (minutes != null && seconds != null)
                      Text(
                        context.l10n?.flash_remaining(minutes, seconds) ??
                            'flash_remaining',
                      ),
                  ],
                ),
              Align(
                alignment: Alignment.centerRight,
                child: StopFlashButton(stopping: stopping, onPressed: onStop),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
