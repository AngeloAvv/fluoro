import 'package:flutter_essentials_kit/extensions/commons.dart';
import 'package:fluoro/misc/mappers/regional_settings_mapper.dart';
import 'package:fluoro/models/regional_settings/get_regional_settings.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/repositories/repository.dart';
import 'package:fluoro/services/local/regional_settings/regional_settings_service.dart';

abstract interface class RegionalSettingsRepository {
  /// The regional settings of the Windows user running Fluoro, or `null` when the host is not
  /// Windows.
  Future<RegionalSettings?> get(GetRegionalSettings params);
}

class const RegionalSettingsRepositoryImpl({
  required final RegionalSettingsService _regionalSettingsService,
  required final RegionalSettingsMapper _regionalSettingsMapper,
  required super.logger,
}) extends Repository implements RegionalSettingsRepository {
  @override
  Future<RegionalSettings?> get(GetRegionalSettings params) =>
      safeCode(() async {
        try {
          logger.info('[$RegionalSettingsRepository] Getting the settings');
          final dto = await _regionalSettingsService.get();
          final settings = dto?.let(_regionalSettingsMapper.from);
          logger.info('[$RegionalSettingsRepository] Got $settings');

          return settings;
        } catch (error, stackTrace) {
          logger.error(
            '[$RegionalSettingsRepository] Error getting the settings',
            error,
            stackTrace,
          );

          rethrow;
        }
      });
}
