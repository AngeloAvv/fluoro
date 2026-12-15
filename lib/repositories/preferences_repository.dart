import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/repositories/repository.dart';
import 'package:fluoro/services/local/preferences/preferences_service.dart';

/// What the user chose and Fluoro remembers across launches.
abstract interface class PreferencesRepository {
  /// The theme of the app (the system's by default).
  Future<ThemeMode> get theme;

  Future<void> setTheme(ThemeMode theme);

  /// Whether a Raw Flash is verified after writing (on by default).
  Future<bool> get verifyAfterFlash;

  Future<void> setVerifyAfterFlash(bool value);
}

class const PreferencesRepositoryImpl({
  required final PreferencesService _preferencesService,
  required super.logger,
}) extends Repository implements PreferencesRepository {
  @override
  Future<ThemeMode> get theme => safeCode(() async {
    try {
      logger.info('[$PreferencesRepository] Getting theme');
      final value = await _preferencesService.theme;
      logger.info('[$PreferencesRepository] Got theme: $value');

      return value;
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesRepository] Error getting theme',
        error,
        stackTrace,
      );

      rethrow;
    }
  });

  @override
  Future<void> setTheme(ThemeMode theme) => safeCode(() async {
    try {
      logger.info('[$PreferencesRepository] Setting theme to $theme');
      await _preferencesService.setTheme(theme);
      logger.info('[$PreferencesRepository] Theme set to $theme');
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesRepository] Error setting theme',
        error,
        stackTrace,
      );

      rethrow;
    }
  });

  @override
  Future<bool> get verifyAfterFlash => safeCode(() async {
    try {
      logger.info('[$PreferencesRepository] Getting verifyAfterFlash');
      final value = await _preferencesService.verifyAfterFlash;
      logger.info('[$PreferencesRepository] Got verifyAfterFlash: $value');

      return value;
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesRepository] Error getting verifyAfterFlash',
        error,
        stackTrace,
      );

      rethrow;
    }
  });

  @override
  Future<void> setVerifyAfterFlash(bool value) => safeCode(() async {
    try {
      logger.info('[$PreferencesRepository] Setting verifyAfterFlash: $value');
      await _preferencesService.setVerifyAfterFlash(value);
      logger.info('[$PreferencesRepository] verifyAfterFlash set to $value');
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesRepository] Error setting verifyAfterFlash',
        error,
        stackTrace,
      );

      rethrow;
    }
  });
}
