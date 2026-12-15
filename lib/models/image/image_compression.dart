/// How an Image file is compressed; `none` for a plain `.iso` / `.img`.
///
/// A compressed Image is decompressed on the fly and can only be copied `Raw`.
enum ImageCompression {
  none,
  xz,
  gzip,
  zstd,
  bzip2;

  bool get isCompressed => this != none;

  /// The format's usual name, shown as is in every language.
  String get label => switch (this) {
    none => '',
    xz => 'xz',
    gzip => 'gzip',
    zstd => 'zstd',
    bzip2 => 'bzip2',
  };
}
