part of 'preferences_bloc.dart';

@freezed
sealed class PreferencesState with _$PreferencesState {
  const factory PreferencesState.initial() = InitialPreferencesState;

  const factory PreferencesState.fetching() = FetchingPreferencesState;

  const factory PreferencesState.fetched({
    required ThemeMode theme,
    required bool verifyAfterFlash,
  }) = FetchedPreferencesState;

  const factory PreferencesState.errorFetching(LocalizedError error) =
      ErrorFetchingPreferencesState;

  const factory PreferencesState.settingTheme() = SettingThemePreferencesState;

  const factory PreferencesState.setTheme(ThemeMode theme) =
      SetThemePreferencesState;

  const factory PreferencesState.errorSettingTheme(LocalizedError error) =
      ErrorSettingThemePreferencesState;

  const factory PreferencesState.settingVerifyAfterFlash() =
      SettingVerifyAfterFlashPreferencesState;

  const factory PreferencesState.errorSettingVerifyAfterFlash(
    LocalizedError error,
  ) = ErrorSettingVerifyAfterFlashPreferencesState;
}

extension PreferencesStateVerifyAfterFlash on PreferencesState {
  /// Whether to verify after a Flash. Until the preference is read, or when it cannot be, it is
  /// on, as by default.
  bool get verifyAfterFlash => switch (this) {
    FetchedPreferencesState(:final verifyAfterFlash) => verifyAfterFlash,
    _ => true,
  };
}
