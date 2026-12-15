import 'dart:async';

import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/models/regional_settings/get_regional_settings.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/repositories/regional_settings_repository.dart';

part 'regional_settings_bloc.freezed.dart';
part 'regional_settings_event.dart';
part 'regional_settings_state.dart';

/// The RegionalSettingsBloc: the language, keyboard and time zone of the Windows user running
/// Fluoro, available only on a Windows host.
class RegionalSettingsBloc({
  required final RegionalSettingsRepository _regionalSettingsRepository,
}) extends Bloc<RegionalSettingsEvent, RegionalSettingsState> {
  this : super(const RegionalSettingsState.initial()) {
    on<GetRegionalSettingsEvent>(_onGet);
  }

  /// Method used to add the [GetRegionalSettingsEvent] event
  void get(GetRegionalSettings params) =>
      add(RegionalSettingsEvent.get(params));

  FutureOr<void> _onGet(
    GetRegionalSettingsEvent event,
    Emitter<RegionalSettingsState> emit,
  ) async {
    emit(const RegionalSettingsState.getting());

    try {
      final settings = await _regionalSettingsRepository.get(event.params);

      emit(RegionalSettingsState.got(settings));
    } on LocalizedError catch (error) {
      emit(RegionalSettingsState.errorGetting(error));
    } catch (_) {
      emit(RegionalSettingsState.errorGetting(GenericError()));
    }
  }
}

extension RegionalSettingsBlocExtension on BuildContext {
  /// Extension method used to get the [RegionalSettingsBloc] instance
  RegionalSettingsBloc get regionalSettingsBloc => read<RegionalSettingsBloc>();

  /// Extension method used to watch the [RegionalSettingsBloc] instance: the widget rebuilds on every state.
  RegionalSettingsBloc get watchRegionalSettingsBloc =>
      watch<RegionalSettingsBloc>();
}
