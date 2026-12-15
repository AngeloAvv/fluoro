part of 'theme.dart';

const _accentDarkest = Color(0xFF1A3B67);
const _accentDarker = Color(0xFF22528F);
const _accentDark = Color(0xFF2B64AE);
const _accentNormal = Color(0xFF3476CE);
const _accentLight = Color(0xFF5A90D8);
const _accentLighter = Color(0xFF80AAE2);
const _accentLightest = Color(0xFFA6C4EB);

const _onAccent = Color(0xFFFFFFFF);
const _disabledFill = Color(0x4DF9F9F9);
const _disabledText = Color(0x5C000000);
const _outline = Color(0x0F000000);
const _critical = Color(0xFFC42B1C);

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
