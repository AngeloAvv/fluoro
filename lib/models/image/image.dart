import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:path/path.dart' as p;
import 'package:fluoro/misc/byte_size.dart';
import 'package:fluoro/models/flash/volume_label.dart';
import 'package:fluoro/models/image/image_compression.dart';
import 'package:fluoro/models/image/image_kind.dart';

part 'image.freezed.dart';

/// An Image the user picked, as recognized by the native core.
@freezed
abstract class Image with _$Image {
  const Image._();

  const factory Image({
    required String path,
    required ImageKind kind,
    required int sizeBytes,
    String? volumeLabel,
    String? installImagePath,
    @Default(0) int installImageSizeBytes,
    @Default(ImageCompression.none) ImageCompression compression,
    @Default(true) bool sizeIsExact,
  }) = _Image;

  /// The file name shown to the user.
  String get name => p.basename(path);

  /// Only a Windows installer gets the Customization step.
  bool get hasCustomization => kind == ImageKind.windowsInstaller;

  /// A compressed Image is decompressed on the fly and can only be copied `Raw`.
  bool get isCompressed => compression.isCompressed;

  /// An Image of an unrecognized kind is flashed only after an explicit confirmation.
  bool get needsConfirmation => kind == ImageKind.unknown;

  /// Whether the Image is copied as is (Write Mode `Raw`) rather than extracted.
  bool get isRaw => kind != ImageKind.windowsInstaller;

  /// The volume label an `Extract` Flash suggests for this Image: its own label as a FAT one.
  VolumeLabel get suggestedVolumeLabel =>
      VolumeLabel.fromImageLabel(volumeLabel);

  /// The size in the largest binary unit that keeps the number readable (`4.7 GB`).
  String get formattedSize => sizeBytes.formattedBytes;
}
