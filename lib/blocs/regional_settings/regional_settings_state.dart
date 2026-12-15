part of 'regional_settings_bloc.dart';

@freezed
sealed class RegionalSettingsState with _$RegionalSettingsState {
  const factory RegionalSettingsState.initial() = InitialRegionalSettingsState;

  const factory RegionalSettingsState.getting() = GettingRegionalSettingsState;

  /// Read; `null` when the host is not Windows.
  const factory RegionalSettingsState.got(RegionalSettings? settings) =
      GotRegionalSettingsState;

  const factory RegionalSettingsState.errorGetting(LocalizedError error) =
      ErrorGettingRegionalSettingsState;
}

extension RegionalSettingsStateSettings on RegionalSettingsState {
  /// The regional settings of the Windows user; `null` until read, when they cannot be, and
  /// on a host that is not Windows: in all those cases the option is not offered.
  RegionalSettings? get settings => switch (this) {
    GotRegionalSettingsState(:final settings) => settings,
    _ => null,
  };
}
