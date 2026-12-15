import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/models/flash/volume_label_error.dart';

part 'volume_label.freezed.dart';

/// The label of the FAT32 volume an `Extract` Flash creates.
@freezed
abstract class VolumeLabel with _$VolumeLabel {
  const VolumeLabel._();

  const factory VolumeLabel(String value) = _VolumeLabel;

  /// The longest label FAT32 holds.
  static const maxLength = 11;

  /// Characters a FAT volume label cannot contain.
  static const forbiddenCharacters = '"*+,./:;<=>?[\\]|';

  /// The label an Image suggests: its own label as a FAT one (upper case, at most
  /// [maxLength] characters, forbidden characters replaced), or [fallback] when it has none.
  factory VolumeLabel.fromImageLabel(String? imageLabel) {
    final cleaned = (imageLabel ?? '')
        .split('')
        .map(
          (character) =>
              forbiddenCharacters.contains(character) ||
                  character.codeUnitAt(0) < 0x20 ||
                  character.codeUnitAt(0) > 0x7e
              ? '_'
              : character.toUpperCase(),
        )
        .take(maxLength)
        .join()
        .trimRight();

    return VolumeLabel(cleaned.isEmpty ? fallback : cleaned);
  }

  /// The label of an Image that has none.
  static const fallback = 'WINDOWS';

  /// What is wrong with the label, or `null` when FAT32 accepts it.
  VolumeLabelError? get error {
    if (value.trim().isEmpty) {
      return VolumeLabelError.empty;
    }
    if (value.length > maxLength) {
      return VolumeLabelError.tooLong;
    }
    if (value.split('').any(forbiddenCharacters.contains) ||
        value.codeUnits.any((unit) => unit < 0x20 || unit > 0x7e)) {
      return VolumeLabelError.forbiddenCharacter;
    }

    return null;
  }

  bool get isValid => error == null;
}
