import 'package:dart_mapper/dart_mapper.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/services/dto/regional_settings/regional_settings_dto.dart';
import 'package:fluoro/services/local/ffi/native_regional_settings.dart';

part 'regional_settings_mapper.g.dart';

@Mapper()
abstract class RegionalSettingsMapper {
  const RegionalSettingsMapper();

  RegionalSettingsDTO fromNative(NativeRegionalSettings settings);

  RegionalSettings from(RegionalSettingsDTO dto);

  RegionalSettingsDTO toDTO(RegionalSettings settings);
}
