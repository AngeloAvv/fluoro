import 'dart:math';

import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/features/theme/extensions/fluoro_colors_extension.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/customization/enums/local_account_name_error.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/option_checkbox.dart';

/// The Customization step of a Windows installer: what to change in Windows Setup.
class CustomizationStep extends StatefulWidget {
  final Customization customization;
  final ValueChanged<Customization>? onChanged;

  /// The regional settings of the Windows user, offered as an option; `null` when there are
  /// none to offer (the host is not Windows).
  final RegionalSettings? regionalSettings;

  const CustomizationStep({
    super.key,
    required this.customization,
    this.regionalSettings,
    this.onChanged,
  });

  @override
  State<CustomizationStep> createState() => _CustomizationStepState();
}

class _CustomizationStepState extends State<CustomizationStep> {
  late final TextEditingController _nameController = TextEditingController(
    text: widget.customization.localAccountName,
  );

  @override
  void didUpdateWidget(CustomizationStep oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (_nameController.text != widget.customization.localAccountName) {
      _nameController.text = widget.customization.localAccountName;
    }
  }

  @override
  void dispose() {
    _nameController.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final customization = widget.customization;
    final regional = widget.regionalSettings;
    final nameError = customization.createLocalAccount
        ? customization.localAccountNameError
        : null;

    return Semantics(
      identifier: customizationStep,
      child: Card(
        padding: const EdgeInsets.all(AppSpacing.sm),
        child: LayoutBuilder(
          builder: (context, constraints) {
            final width = min(
              constraints.maxWidth,
              AppSpacing.cardMaxWidth - 2 * AppSpacing.sm,
            );
            final labelWidth = width - AppSpacing.checkboxExtent;

            return SizedBox(
              width: width,
              child: Column(
                spacing: AppSpacing.sm,
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    context.l10n?.customization_title ?? 'customization_title',
                    style: context.theme.typography.subtitle,
                  ),
                  OptionCheckbox(
                    identifier: removeRequirementsCheckbox,
                    checked: customization.removeRequirements,
                    width: labelWidth,
                    label:
                        context.l10n?.customization_remove_requirements ??
                        'customization_remove_requirements',
                    onChanged: (value) => _change(
                      customization.copyWith(removeRequirements: value),
                    ),
                  ),
                  OptionCheckbox(
                    identifier: removeOnlineAccountCheckbox,
                    checked: customization.removeOnlineAccount,
                    width: labelWidth,
                    label:
                        context.l10n?.customization_remove_online_account ??
                        'customization_remove_online_account',
                    onChanged: (value) => _change(
                      customization.copyWith(removeOnlineAccount: value),
                    ),
                  ),
                  OptionCheckbox(
                    identifier: skipPrivacyQuestionsCheckbox,
                    checked: customization.skipPrivacyQuestions,
                    width: labelWidth,
                    label:
                        context.l10n?.customization_skip_privacy_questions ??
                        'customization_skip_privacy_questions',
                    onChanged: (value) => _change(
                      customization.copyWith(skipPrivacyQuestions: value),
                    ),
                  ),
                  OptionCheckbox(
                    identifier: disableBitLockerCheckbox,
                    checked: customization.disableBitLocker,
                    width: labelWidth,
                    label:
                        context.l10n?.customization_disable_bitlocker ??
                        'customization_disable_bitlocker',
                    onChanged: (value) => _change(
                      customization.copyWith(disableBitLocker: value),
                    ),
                  ),
                  OptionCheckbox(
                    identifier: createLocalAccountCheckbox,
                    checked: customization.createLocalAccount,
                    width: labelWidth,
                    label:
                        context.l10n?.customization_create_local_account ??
                        'customization_create_local_account',
                    onChanged: (value) => _change(
                      customization.copyWith(createLocalAccount: value),
                    ),
                  ),
                  if (regional != null)
                    Column(
                      spacing: AppSpacing.xxs,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        OptionCheckbox(
                          identifier: applyRegionalSettingsCheckbox,
                          checked: customization.applyRegionalSettings,
                          width: labelWidth,
                          label:
                              context
                                  .l10n
                                  ?.customization_apply_regional_settings ??
                              'customization_apply_regional_settings',
                          onChanged: (value) => _change(
                            customization.copyWith(
                              applyRegionalSettings: value,
                            ),
                          ),
                        ),
                        Padding(
                          padding: const EdgeInsetsDirectional.only(
                            start: AppSpacing.checkboxExtent,
                          ),
                          child: Text(
                            context.l10n?.customization_regional_settings_hint(
                                  regional.language,
                                  regional.inputLocale,
                                  regional.timeZone,
                                ) ??
                                'customization_regional_settings_hint',
                            style: context.theme.typography.caption,
                          ),
                        ),
                      ],
                    ),
                  if (customization.createLocalAccount)
                    Column(
                      spacing: AppSpacing.xxs,
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Semantics(
                          identifier: localAccountNameField,
                          child: TextBox(
                            controller: _nameController,
                            placeholder:
                                context
                                    .l10n
                                    ?.customization_local_account_name ??
                                'customization_local_account_name',
                            enabled: widget.onChanged != null,
                            onChanged: (value) => _change(
                              customization.copyWith(localAccountName: value),
                            ),
                          ),
                        ),
                        Text(
                          nameError?.localizedString(context) ??
                              context.l10n?.customization_local_account_hint ??
                              'customization_local_account_hint',
                          style: context.theme.typography.caption
                              ?.copyWith(
                                color: nameError == null
                                    ? null
                                    : context.fluoroColors.fieldError,
                              ),
                        ),
                      ],
                    ),
                ],
              ),
            );
          },
        ),
      ),
    );
  }

  void _change(Customization customization) =>
      widget.onChanged?.call(customization);
}
