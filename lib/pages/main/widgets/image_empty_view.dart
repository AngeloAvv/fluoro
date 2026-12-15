import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';
import 'package:fluoro/features/theme/extensions/fluoro_colors_extension.dart';

/// The Image step before any Image is picked.
class ImageEmptyView extends StatelessWidget {
  final GestureTapCallback? onSelect;

  const ImageEmptyView({super.key, this.onSelect});

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: imageEmptyView,
        child: Center(
          child: Column(
            spacing: AppSpacing.md,
            mainAxisSize: MainAxisSize.min,
            children: [
              Icon(
                FluentIcons.open_file,
                size: AppSpacing.iconLarge,
                color: context.fluoroColors.emptyViewIcon,
              ),
              Text(
                context.l10n?.image_step_title ?? 'image_step_title',
                style: context.theme.typography.subtitle,
              ),
              Text(context.l10n?.image_drop_hint ?? 'image_drop_hint'),
              Semantics(
                identifier: selectImageButton,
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
