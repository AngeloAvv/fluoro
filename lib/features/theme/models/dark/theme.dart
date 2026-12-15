import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/theme/models/fluoro_colors.dart';

part 'colors.dart';
part 'typography.dart';

/// The Fluoro theme in its dark brightness.
final FluentThemeData darkTheme = FluentThemeData(
  brightness: Brightness.dark,
  accentColor: _accent,
  scaffoldBackgroundColor: _background,
  typography: _typography,
  visualDensity: VisualDensity.standard,
);

const FluoroColors darkFluoroColors = _fluoroColors;
