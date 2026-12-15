part of 'theme.dart';

const _accentDarkest = Color(0xFF1A3B67);
const _accentDarker = Color(0xFF22528F);
const _accentDark = Color(0xFF2B64AE);
const _accentNormal = Color(0xFF3476CE);
const _accentLight = Color(0xFF5A90D8);
const _accentLighter = Color(0xFF80AAE2);
const _accentLightest = Color(0xFFA6C4EB);

const _background = Color(0xFF141A24);
const _onAccent = Color(0xFF000000);
const _disabledFill = Color(0x0BFFFFFF);
const _disabledText = Color(0x5DFFFFFF);
const _outline = Color(0x19000000);
const _critical = Color(0xFFFF99A4);

final _accent = AccentColor.swatch(const <String, Color>{
  'darkest': _accentDarkest,
  'darker': _accentDarker,
  'dark': _accentDark,
  'normal': _accentNormal,
  'light': _accentLight,
  'lighter': _accentLighter,
  'lightest': _accentLightest,
});

const _fluoroColors = FluoroColors(
  stepActiveFill: _accentNormal,
  stepActiveLabel: _onAccent,
  stepInactiveFill: _disabledFill,
  stepInactiveLabel: _disabledText,
  dropTargetIdleBorder: _outline,
  dropTargetActiveBorder: _accentNormal,
  fieldError: _critical,
  emptyViewIcon: _accentNormal,
);
