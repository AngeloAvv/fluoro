part of 'regional_settings_bloc.dart';

@freezed
sealed class RegionalSettingsEvent with _$RegionalSettingsEvent {
  const factory RegionalSettingsEvent.get(GetRegionalSettings params) =
      GetRegionalSettingsEvent;
}
