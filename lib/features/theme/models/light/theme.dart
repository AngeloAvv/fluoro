import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/features/theme/models/fluoro_colors.dart';

part 'colors.dart';
part 'typography.dart';

/// The Fluoro theme in its light brightness.
final FluentThemeData lightTheme = FluentThemeData(
  brightness: Brightness.light,
  accentColor: _accent,
  typography: _typography,
  visualDensity: VisualDensity.standard,
);

const FluoroColors lightFluoroColors = _fluoroColors;
