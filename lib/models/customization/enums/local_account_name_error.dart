import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

/// Why a name cannot be a Windows local user name.
enum LocalAccountNameError {
  empty,
  tooLong,
  forbiddenCharacter,
  badEdges,
  reserved,
}

extension LocalAccountNameErrorLocalizations on LocalAccountNameError {
  String localizedString(BuildContext context) {
    final l10n = context.l10n;

    return switch (this) {
      LocalAccountNameError.empty =>
        l10n?.customization_account_name_empty ??
            'customization_account_name_empty',
      LocalAccountNameError.tooLong =>
        l10n?.customization_account_name_too_long ??
            'customization_account_name_too_long',
      LocalAccountNameError.forbiddenCharacter =>
        l10n?.customization_account_name_forbidden_character ??
            'customization_account_name_forbidden_character',
      LocalAccountNameError.badEdges =>
        l10n?.customization_account_name_bad_edges ??
            'customization_account_name_bad_edges',
      LocalAccountNameError.reserved =>
        l10n?.customization_account_name_reserved ??
            'customization_account_name_reserved',
    };
  }
}
