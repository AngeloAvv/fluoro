import 'package:fluent_ui/fluent_ui.dart' hide Image;
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/image/image_kind.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';

/// The picked Image: name, size and Image Kind, with a way to replace it when [onChange] is
/// given (only the Image step offers it).
class ImageSummary extends StatelessWidget {
  final Image image;
  final GestureTapCallback? onChange;

  const ImageSummary({super.key, required this.image, this.onChange});

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: imageSummary,
        child: Center(
          child: Card(
            child: SizedBox(
              width: AppSpacing.cardMaxWidth,
              child: Column(
                spacing: AppSpacing.sm,
                crossAxisAlignment: CrossAxisAlignment.start,
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    image.name,
                    style: context.theme.typography.subtitle,
                  ),
                  if (image.sizeIsExact)
                    Text(
                      '${context.l10n?.image_detail_size ?? 'image_detail_size'}: '
                      '${image.formattedSize}',
                    ),
                  if (!image.sizeIsExact)
                    Text(
                      '${context.l10n?.image_detail_compressed_size ?? 'image_detail_compressed_size'}: '
                      '${image.formattedSize}',
                    ),
                  if (image.isCompressed)
                    Text(
                      '${context.l10n?.image_detail_compression ?? 'image_detail_compression'}: '
                      '${image.compression.label}',
                    ),
                  Text(
                    '${context.l10n?.image_detail_kind ?? 'image_detail_kind'}: '
                    '${image.kind.localizedString(context) ?? image.kind.name}',
                  ),
                  if (image.volumeLabel != null)
                    Text(
                      '${context.l10n?.image_detail_label ?? 'image_detail_label'}: '
                      '${image.volumeLabel}',
                    ),
                  if (image.isCompressed)
                    Semantics(
                      identifier: imageRawOnlyNotice,
                      child: InfoBar(
                        title: Text(
                          context.l10n?.image_raw_only_notice ??
                              'image_raw_only_notice',
                        ),
                      ),
                    ),
                  if (!image.sizeIsExact)
                    Semantics(
                      identifier: imageSizeLowerBoundNotice,
                      child: InfoBar(
                        severity: InfoBarSeverity.warning,
                        title: Text(
                          context.l10n?.image_size_lower_bound_notice ??
                              'image_size_lower_bound_notice',
                        ),
                      ),
                    ),
                  if (image.needsConfirmation)
                    Semantics(
                      identifier: imageUnknownNotice,
                      child: InfoBar(
                        severity: InfoBarSeverity.warning,
                        title: Text(
                          context.l10n?.image_unknown_notice ??
                              'image_unknown_notice',
                        ),
                      ),
                    ),
                  if (onChange != null)
                    Semantics(
                      identifier: changeImageButton,
                      child: Button(
                        onPressed: onChange,
                        child: Text(
                          context.l10n?.image_change_button ??
                              'image_change_button',
                        ),
                      ),
                    ),
                ],
              ),
            ),
          ),
        ),
      );
}
