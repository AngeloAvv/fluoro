import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';

/// What the Customization will do, read-only, for the Drive step: the options in use, one line
/// each.
class CustomizationRecap extends StatelessWidget {
  final Customization customization;

  /// Whether the regional settings are offered, as they are only on a Windows host.
  final bool regionalSettingsOffered;

  const CustomizationRecap({
    super.key,
    required this.customization,
    this.regionalSettingsOffered = false,
  });

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: customizationRecap,
    child: Center(
      child: Card(
        child: SizedBox(
          width: AppSpacing.cardMaxWidth,
          child: Column(
            spacing: AppSpacing.xs,
            crossAxisAlignment: CrossAxisAlignment.start,
            mainAxisSize: MainAxisSize.min,
            children: [
              Text(
                context.l10n?.step_customization ?? 'step_customization',
                style: context.theme.typography.subtitle,
              ),
              if (customization.removeRequirements)
                Text(
                  context.l10n?.customization_remove_requirements ??
                      'customization_remove_requirements',
                ),
              if (customization.removeOnlineAccount)
                Text(
                  context.l10n?.customization_remove_online_account ??
                      'customization_remove_online_account',
                ),
              if (customization.skipPrivacyQuestions)
                Text(
                  context.l10n?.customization_skip_privacy_questions ??
                      'customization_skip_privacy_questions',
                ),
              if (customization.disableBitLocker)
                Text(
                  context.l10n?.customization_disable_bitlocker ??
                      'customization_disable_bitlocker',
                ),
              if (customization.createLocalAccount)
                Text(
                  context.l10n?.customization_recap_local_account(
                        customization.localAccountName,
                      ) ??
                      'customization_recap_local_account',
                ),
              if (regionalSettingsOffered &&
                  customization.applyRegionalSettings)
                Text(
                  context.l10n?.customization_apply_regional_settings ??
                      'customization_apply_regional_settings',
                ),
              if (customization.isStockWhere(
                regionalSettingsOffered: regionalSettingsOffered,
              ))
                Text(
                  context.l10n?.customization_recap_none ??
                      'customization_recap_none',
                ),
            ],
          ),
        ),
      ),
    ),
  );
}
