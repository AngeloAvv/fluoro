import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';

/// A fluent checkbox whose label has the explicit [width] a checkbox label needs: fluent's own
/// does not wrap by itself.
class OptionCheckbox extends StatelessWidget {
  final String identifier;
  final bool checked;
  final double width;
  final String label;
  final ValueChanged<bool>? onChanged;

  const OptionCheckbox({
    super.key,
    required this.identifier,
    required this.checked,
    required this.width,
    required this.label,
    this.onChanged,
  });

  @override
  Widget build(BuildContext context) => Semantics(
    identifier: identifier,
    child: Checkbox(
      checked: checked,
      onChanged: onChanged?.let(
        (callback) =>
            (bool? value) => callback(value ?? false),
      ),
      content: SizedBox(width: width, child: Text(label)),
    ),
  );
}
