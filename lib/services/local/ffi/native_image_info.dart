/// Plain Dart copy of the native `FluoroImageInfo` struct, free of any `dart:ffi` type.
class NativeImageInfo {
  final String path;
  final int kind;
  final int sizeBytes;
  final String? volumeLabel;
  final String? installImagePath;
  final int installImageSizeBytes;
  final int compression;
  final bool sizeIsExact;

  const NativeImageInfo({
    required this.path,
    required this.kind,
    required this.sizeBytes,
    required this.volumeLabel,
    required this.installImagePath,
    required this.installImageSizeBytes,
    required this.compression,
    required this.sizeIsExact,
  });
}
