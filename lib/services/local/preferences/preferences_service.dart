import 'dart:async';

import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/services/dto/customization/customization_dto.dart';
import 'package:fluoro/services/service.dart';
import 'package:shared_preferences/shared_preferences.dart';

/// What the user chose and Fluoro remembers across launches.
abstract interface class PreferencesService {
  /// The theme of the app. The system's until the user chooses one.
  Future<ThemeMode> get theme;

  Future<void> setTheme(ThemeMode theme);

  /// Whether a Raw Flash is verified after writing. On until the user turns it off.
  Future<bool> get verifyAfterFlash;

  Future<void> setVerifyAfterFlash(bool value);

  /// The Customization of the last launches. On the first run: requirements, online account
  /// and privacy questions removed; no local account (named nothing yet), BitLocker left on and
  /// the regional settings left to Setup.
  Future<CustomizationDTO> get customization;

  Future<void> setCustomization(CustomizationDTO value);
}

class const PreferencesServiceImpl({
  required final Future<SharedPreferences> _sharedPreferences,
  required super.logger,
}) extends Service implements PreferencesService {
  static const _themeKey = 'theme';
  static const _verifyAfterFlashKey = 'verifyAfterFlash';
  static const _removeRequirementsKey = 'customization.removeRequirements';
  static const _removeOnlineAccountKey = 'customization.removeOnlineAccount';
  static const _skipPrivacyQuestionsKey = 'customization.skipPrivacyQuestions';
  static const _disableBitLockerKey = 'customization.disableBitLocker';
  static const _createLocalAccountKey = 'customization.createLocalAccount';
  static const _localAccountNameKey = 'customization.localAccountName';
  static const _applyRegionalSettingsKey =
      'customization.applyRegionalSettings';

  @override
  Future<ThemeMode> get theme async {
    try {
      logger.info('[$PreferencesService] Getting theme');
      final prefs = await _sharedPreferences;
      final name = prefs.getString(_themeKey) ?? ThemeMode.system.name;
      final value = ThemeMode.values.firstWhere((theme) => theme.name == name);
      logger.info('[$PreferencesService] theme: $value');

      return value;
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesService] Error getting theme',
        error,
        stackTrace,
      );

      rethrow;
    }
  }

  @override
  Future<void> setTheme(ThemeMode theme) async {
    try {
      logger.info('[$PreferencesService] Setting theme: $theme');
      final prefs = await _sharedPreferences;
      await prefs.setString(_themeKey, theme.name);
      logger.info('[$PreferencesService] theme set to $theme');
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesService] Error setting theme',
        error,
        stackTrace,
      );

      rethrow;
    }
  }

  @override
  Future<bool> get verifyAfterFlash async {
    try {
      logger.info('[$PreferencesService] Getting verifyAfterFlash');
      final prefs = await _sharedPreferences;
      final value = prefs.getBool(_verifyAfterFlashKey) ?? true;
      logger.info('[$PreferencesService] verifyAfterFlash: $value');

      return value;
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesService] Error getting verifyAfterFlash',
        error,
        stackTrace,
      );

      rethrow;
    }
  }

  @override
  Future<void> setVerifyAfterFlash(bool value) async {
    try {
      logger.info('[$PreferencesService] Setting verifyAfterFlash: $value');
      final prefs = await _sharedPreferences;
      await prefs.setBool(_verifyAfterFlashKey, value);
      logger.info('[$PreferencesService] verifyAfterFlash set to $value');
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesService] Error setting verifyAfterFlash',
        error,
        stackTrace,
      );

      rethrow;
    }
  }

  @override
  Future<CustomizationDTO> get customization async {
    try {
      logger.info('[$PreferencesService] Getting customization');
      final prefs = await _sharedPreferences;
      final value = CustomizationDTO(
        removeRequirements: prefs.getBool(_removeRequirementsKey) ?? true,
        removeOnlineAccount: prefs.getBool(_removeOnlineAccountKey) ?? true,
        skipPrivacyQuestions: prefs.getBool(_skipPrivacyQuestionsKey) ?? true,
        disableBitLocker: prefs.getBool(_disableBitLockerKey) ?? false,
        createLocalAccount: prefs.getBool(_createLocalAccountKey) ?? false,
        localAccountName: prefs.getString(_localAccountNameKey) ?? '',
        applyRegionalSettings:
            prefs.getBool(_applyRegionalSettingsKey) ?? false,
      );
      logger.info('[$PreferencesService] customization: $value');

      return value;
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesService] Error getting customization',
        error,
        stackTrace,
      );

      rethrow;
    }
  }

  @override
  Future<void> setCustomization(CustomizationDTO value) async {
    try {
      logger.info('[$PreferencesService] Setting customization: $value');
      final prefs = await _sharedPreferences;
      await Future.wait([
        prefs.setBool(_removeRequirementsKey, value.removeRequirements),
        prefs.setBool(_removeOnlineAccountKey, value.removeOnlineAccount),
        prefs.setBool(_skipPrivacyQuestionsKey, value.skipPrivacyQuestions),
        prefs.setBool(_disableBitLockerKey, value.disableBitLocker),
        prefs.setBool(_createLocalAccountKey, value.createLocalAccount),
        prefs.setString(_localAccountNameKey, value.localAccountName),
        prefs.setBool(_applyRegionalSettingsKey, value.applyRegionalSettings),
      ]);
      logger.info('[$PreferencesService] customization set');
    } catch (error, stackTrace) {
      logger.error(
        '[$PreferencesService] Error setting customization',
        error,
        stackTrace,
      );

      rethrow;
    }
  }
}
