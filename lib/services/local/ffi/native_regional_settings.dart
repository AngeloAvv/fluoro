/// Plain Dart copy of the native `FluoroRegionalSettings` struct, free of any `dart:ffi` type.
class NativeRegionalSettings {
  final String language;
  final String inputLocale;
  final String timeZone;

  const NativeRegionalSettings({
    required this.language,
    required this.inputLocale,
    required this.timeZone,
  });

  @override
  bool operator ==(Object other) =>
      identical(this, other) ||
      other is NativeRegionalSettings &&
          language == other.language &&
          inputLocale == other.inputLocale &&
          timeZone == other.timeZone;

  @override
  int get hashCode => Object.hash(language, inputLocale, timeZone);
}
