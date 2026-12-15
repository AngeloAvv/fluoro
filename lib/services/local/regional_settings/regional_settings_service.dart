import 'package:flutter_essentials_kit/extensions/commons.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/services/dto/regional_settings/regional_settings_dto.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:fluoro/services/service.dart';

/// The regional settings of the Windows user running Fluoro, read by the native core.
abstract interface class RegionalSettingsService {
  /// The current user's language, keyboard and time zone, or `null` when Fluoro does not run
  /// on Windows: there is no Windows user to read them from.
  Future<RegionalSettingsDTO?> get();
}

class const RegionalSettingsServiceImpl({
  required final FluoroLibrary _fluoroLibrary,
  required final RegionalSettingsMapper _regionalSettingsMapper,
  required final bool _isWindowsHost,
  required super.logger,
}) extends Service implements RegionalSettingsService {
  @override
  Future<RegionalSettingsDTO?> get() async {
    try {
      logger.info('[$RegionalSettingsService] Getting the regional settings');
      if (!_isWindowsHost) {
        logger.info('[$RegionalSettingsService] Not a Windows host: none');

        return null;
      }
      final native = await _fluoroLibrary.currentRegionalSettings();
      final dto = native?.let(_regionalSettingsMapper.fromNative);
      logger.info('[$RegionalSettingsService] Regional settings: $dto');

      return dto;
    } catch (error, stackTrace) {
      logger.error(
        '[$RegionalSettingsService] Error getting the regional settings',
        error,
        stackTrace,
      );

      rethrow;
    }
  }
}
