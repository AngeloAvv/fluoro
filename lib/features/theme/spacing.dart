/// The spacing, sizes and widths of the UI, derived from a 4 px base unit. They are the same
/// in the light and the dark theme, so they are plain constants, not part of the theme.
abstract class AppSpacing {
  static const double _unit = 4;

  static const double xxs = _unit;
  static const double xs = 2 * _unit;
  static const double sm = 3 * _unit;
  static const double md = 4 * _unit;
  static const double lg = 6 * _unit;
  static const double xlg = 8 * _unit;
  static const double xxlg = 12 * _unit;

  /// The big pictogram of an empty, success or error view.
  static const double iconLarge = xxlg;

  /// The numbered circle of a step of the flow.
  static const double stepBadge = 7 * _unit;

  /// The outline of the area an Image is dropped on.
  static const double dropTargetBorder = _unit / 2;

  /// What a checkbox takes beside its label: the box and its gap.
  static const double checkboxExtent = 7 * _unit;

  /// The widest a card of the Image and Customization column grows.
  static const double cardMaxWidth = 105 * _unit;

  /// The widest the progress of a Flash grows.
  static const double progressMaxWidth = 120 * _unit;

  /// The widest a checkbox label of a dialog grows before it wraps.
  static const double dialogLabelMaxWidth = 70 * _unit;

  /// Share of the width of the Image column and of the Drive column.
  static const int imageColumnFlex = 2;
  static const int driveColumnFlex = 3;
}
