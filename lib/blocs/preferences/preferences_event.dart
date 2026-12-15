part of 'preferences_bloc.dart';

@freezed
sealed class PreferencesEvent with _$PreferencesEvent {
  const factory PreferencesEvent.fetch() = FetchPreferencesEvent;

  const factory PreferencesEvent.setTheme(ThemeMode theme) =
      SetThemePreferencesEvent;

  const factory PreferencesEvent.setVerifyAfterFlash(bool value) =
      SetVerifyAfterFlashPreferencesEvent;
}
