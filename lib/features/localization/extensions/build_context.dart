import 'package:flutter/widgets.dart';
import 'package:fluoro/features/localization/app_localizations.dart';

extension BuildContextLocalizations on BuildContext {
  AppLocalizations? get l10n => AppLocalizations.of(this);
}
