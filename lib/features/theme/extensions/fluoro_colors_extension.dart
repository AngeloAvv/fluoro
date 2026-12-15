import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/theme/extensions/theme_extension.dart';
import 'package:fluoro/features/theme/models/dark/theme.dart';
import 'package:fluoro/features/theme/models/fluoro_colors.dart';
import 'package:fluoro/features/theme/models/light/theme.dart';

extension BuildContextFluoroColors on BuildContext {
  /// The colors of Fluoro's own widgets, for the brightness of the theme in effect.
  FluoroColors get fluoroColors => switch (theme.brightness) {
    Brightness.light => lightFluoroColors,
    Brightness.dark => darkFluoroColors,
  };
}
