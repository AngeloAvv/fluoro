import 'package:fluent_ui/fluent_ui.dart';

/// The colors of Fluoro's own widgets, one set per brightness. Widgets read them through
/// `context.fluoroColors`; the values are the private tokens of the light and dark theme.
///
/// `FluentThemeData` has no `extensions` (Material's `ThemeData` does), so this is the
/// fluent_ui equivalent of a `ThemeExtension`: an immutable value, selected by brightness.
@immutable
class FluoroColors {
  /// The numbered circle of the current step of the flow, and the number in it.
  final Color stepActiveFill;
  final Color stepActiveLabel;

  /// The circle and the label of the steps that are not the current one.
  final Color stepInactiveFill;
  final Color stepInactiveLabel;

  /// The outline of the Image drop area, idle and while a file is dragged over it.
  final Color dropTargetIdleBorder;
  final Color dropTargetActiveBorder;

  /// The text that says what is wrong with what the user typed.
  final Color fieldError;

  /// The big pictogram of the empty view.
  final Color emptyViewIcon;

  const FluoroColors({
    required this.stepActiveFill,
    required this.stepActiveLabel,
    required this.stepInactiveFill,
    required this.stepInactiveLabel,
    required this.dropTargetIdleBorder,
    required this.dropTargetActiveBorder,
    required this.fieldError,
    required this.emptyViewIcon,
  });
}
