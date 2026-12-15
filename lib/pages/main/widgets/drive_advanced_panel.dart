import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/localization/extensions/build_context.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/features/theme/spacing.dart';

/// The collapsed Advanced panel of the Drive step: "Show all drives", and the options of a
/// Windows installer Flash ([extractOptions], absent for a `Raw` Flash).
class DriveAdvancedPanel extends StatelessWidget {
  final bool showAll;
  final ValueChanged<bool>? onShowAllChanged;
  final Widget? extractOptions;

  const DriveAdvancedPanel({
    super.key,
    required this.showAll,
    this.onShowAllChanged,
    this.extractOptions,
  });

  @override
  Widget build(BuildContext context) => Semantics(
        identifier: driveAdvancedPanel,
        child: Expander(
          header: Text(context.l10n?.drive_advanced ?? 'drive_advanced'),
          content: Column(
            spacing: AppSpacing.md,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Semantics(
                identifier: showAllDrivesToggle,
                child: ToggleSwitch(
                  checked: showAll,
                  onChanged: onShowAllChanged,
                  content: Text(
                    context.l10n?.drive_show_all ?? 'drive_show_all',
                  ),
                ),
              ),
              ?extractOptions,
            ],
          ),
        ),
      );
}
