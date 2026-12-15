import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';

class GenericError extends LocalizedError {
  @override
  String? localizedString(BuildContext context) => context.l10n?.error_generic;

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is GenericError && runtimeType == other.runtimeType;

  @override
  int get hashCode => runtimeType.hashCode;
}
