import 'package:fluent_ui/fluent_ui.dart';

extension BuildContextTheme on BuildContext {
  FluentThemeData get theme => FluentTheme.of(this);
}
