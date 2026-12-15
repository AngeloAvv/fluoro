import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';

/// The Image step when the chosen file could not be used.
class ImageErrorView extends StatelessWidget {
  final LocalizedError error;
  final GestureTapCallback? onSelect;

  const ImageErrorView({super.key, required this.error, this.onSelect});

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: imageErrorView,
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
                identifier: selectAnotherImageButton,
                child: FilledButton(
                  onPressed: onSelect,
                  child: Text(
                    context.l10n?.image_select_button ?? 'image_select_button',
                  ),
                ),
              ),
            ],
          ),
        ),
      );
}
