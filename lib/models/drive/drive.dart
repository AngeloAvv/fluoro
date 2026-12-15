import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/misc/byte_size.dart';
import 'package:fluoro/models/image/image.dart';

part 'drive.freezed.dart';

/// A removable or fixed storage unit an Image can be flashed onto.
@freezed
abstract class Drive with _$Drive {
  /// Above this size the user is asked to double-check the Drive.
  static const largeDriveBytes = 128 * 1024 * 1024 * 1024;

  const Drive._();

  const factory Drive({
    required String id,
    required String name,
    required int sizeBytes,
    required String devicePath,
    required bool removable,
    required bool usb,

    /// The OS runs from this Drive.
    required bool system,
  }) = _Drive;

  /// A removable or USB Drive: the ones shown by default.
  bool get isExternal => removable || usb;

  /// Larger than [largeDriveBytes]: probably not the stick the user means.
  bool get isLarge => sizeBytes > largeDriveBytes;

  String get formattedSize => sizeBytes.formattedBytes;

  /// The Image does not fit on this Drive.
  bool isTooSmallFor(Image image) => sizeBytes < image.sizeBytes;

  /// The system disk and a Drive too small for [image] can never be chosen.
  bool isSelectableFor(Image image) => !system && !isTooSmallFor(image);
}
