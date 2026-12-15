import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/misc/mappers/flash_phase_mapper.dart';
import 'package:fluoro/misc/mappers/partition_scheme_mapper.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/models/flash/create_flash.dart';
import 'package:fluoro/models/flash/delete_flash.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/services/dto/flash/create_flash_dto.dart';
import 'package:fluoro/services/dto/flash/delete_flash_dto.dart';
import 'package:fluoro/services/dto/flash/flash_progress_dto.dart';
import 'package:fluoro/services/dto/regional_settings/regional_settings_dto.dart';
import 'package:fluoro/services/local/ffi/native_flash_progress.dart';
import 'package:fluoro/services/local/ffi/native_flash_request.dart';
import 'package:fluoro/services/local/ffi/native_regional_settings.dart';

part 'flash_mapper.g.dart';

@Mapper(
  uses: {FlashPhaseMapper, PartitionSchemeMapper, RegionalSettingsMapper},
)
abstract class FlashMapper {
  const FlashMapper();

  FlashProgressDTO fromNative(NativeFlashProgress progress);

  @Mapping(
    target: 'elapsed',
    expression: 'Duration(milliseconds: dto.elapsedMs)',
  )
  FlashProgress from(FlashProgressDTO dto);

  @Mapping(target: 'imagePath', source: 'image.path')
  @Mapping(target: 'driveId', source: 'drive.id')
  @Mapping(
    target: 'removeRequirements',
    source: 'customization.removeRequirements',
  )
  @Mapping(
    target: 'removeOnlineAccount',
    source: 'customization.removeOnlineAccount',
  )
  @Mapping(
    target: 'skipPrivacyQuestions',
    source: 'customization.skipPrivacyQuestions',
  )
  @Mapping(
    target: 'disableBitLocker',
    source: 'customization.disableBitLocker',
  )
  @Mapping(target: 'localAccountName', source: 'customization.accountToCreate')
  CreateFlashDTO toCreate(CreateFlash params);

  NativeRegionalSettings toNativeRegionalSettings(RegionalSettingsDTO dto);

  NativeFlashRequest toNativeRequest(CreateFlashDTO dto);

  @Mapping(target: 'driveId', source: 'drive.id')
  DeleteFlashDTO toDelete(DeleteFlash params);
}
