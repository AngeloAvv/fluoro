import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/flash/partition_scheme.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';

part 'create_flash.freezed.dart';

/// Operation model: Flash [image] onto [drive].
@freezed
abstract class CreateFlash with _$CreateFlash {
  const CreateFlash._();

  const factory CreateFlash({
    required Image image,
    required Drive drive,

    /// Read the Drive back and compare it with the Image after writing.
    required bool verify,

    /// What to change in a Windows installer; only an `Extract` Flash of one uses it.
    required Customization customization,

    /// The regional settings of the Windows user to apply to the installation, read by the
    /// caller; `null` for none. Only an `Extract` Flash of a Windows installer uses them.
    RegionalSettings? regionalSettings,

    /// The partition table of an `Extract` Flash (a Windows installer); `Raw` ignores it.
    @Default(PartitionScheme.mbr) PartitionScheme partitionScheme,

    /// The volume label of an `Extract` Flash; `null` keeps the Image's own.
    String? volumeLabel,
  }) = _CreateFlash;
}
