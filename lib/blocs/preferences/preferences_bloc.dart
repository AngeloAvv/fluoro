import 'dart:async';

import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/repositories/preferences_repository.dart';

part 'preferences_bloc.freezed.dart';
part 'preferences_event.dart';
part 'preferences_state.dart';

/// The PreferencesBloc: what the user chose in earlier launches, the theme of the app and
/// whether a Flash is verified.
class PreferencesBloc({
  required final PreferencesRepository _preferencesRepository,
}) extends Bloc<PreferencesEvent, PreferencesState> {
  this : super(const PreferencesState.initial()) {
    on<FetchPreferencesEvent>(_onFetch);
    on<SetThemePreferencesEvent>(_onSetTheme);
    on<SetVerifyAfterFlashPreferencesEvent>(_onSetVerifyAfterFlash);
  }

  /// Method used to add the [FetchPreferencesEvent] event
  void fetch() => add(const PreferencesEvent.fetch());

  /// Method used to add the [SetThemePreferencesEvent] event
  void setTheme(ThemeMode theme) => add(PreferencesEvent.setTheme(theme));

  /// Method used to add the [SetVerifyAfterFlashPreferencesEvent] event
  void setVerifyAfterFlash(bool value) =>
      add(PreferencesEvent.setVerifyAfterFlash(value));

  FutureOr<void> _onFetch(
    FetchPreferencesEvent event,
    Emitter<PreferencesState> emit,
  ) async {
    emit(const PreferencesState.fetching());

    try {
      final theme = await _preferencesRepository.theme;
      final verifyAfterFlash = await _preferencesRepository.verifyAfterFlash;

      emit(
        PreferencesState.fetched(
          theme: theme,
          verifyAfterFlash: verifyAfterFlash,
        ),
      );
    } on LocalizedError catch (error) {
      emit(PreferencesState.errorFetching(error));
    } catch (_) {
      emit(PreferencesState.errorFetching(GenericError()));
    }
  }

  FutureOr<void> _onSetTheme(
    SetThemePreferencesEvent event,
    Emitter<PreferencesState> emit,
  ) async {
    final verifyAfterFlash = state.verifyAfterFlash;

    emit(const PreferencesState.settingTheme());

    try {
      await _preferencesRepository.setTheme(event.theme);

      emit(PreferencesState.setTheme(event.theme));
    } on LocalizedError catch (error) {
      emit(PreferencesState.errorSettingTheme(error));
    } catch (_) {
      emit(PreferencesState.errorSettingTheme(GenericError()));
    }

    emit(
      PreferencesState.fetched(
        theme: event.theme,
        verifyAfterFlash: verifyAfterFlash,
      ),
    );
  }

  FutureOr<void> _onSetVerifyAfterFlash(
    SetVerifyAfterFlashPreferencesEvent event,
    Emitter<PreferencesState> emit,
  ) async {
    final theme = switch (state) {
      FetchedPreferencesState(:final theme) => theme,
      _ => ThemeMode.system,
    };

    emit(const PreferencesState.settingVerifyAfterFlash());

    try {
      await _preferencesRepository.setVerifyAfterFlash(event.value);
    } on LocalizedError catch (error) {
      emit(PreferencesState.errorSettingVerifyAfterFlash(error));
    } catch (_) {
      emit(PreferencesState.errorSettingVerifyAfterFlash(GenericError()));
    }

    emit(
      PreferencesState.fetched(theme: theme, verifyAfterFlash: event.value),
    );
  }
}

extension PreferencesBlocExtension on BuildContext {
  /// Extension method used to get the [PreferencesBloc] instance
  PreferencesBloc get preferencesBloc => read<PreferencesBloc>();

  /// Extension method used to watch the [PreferencesBloc] instance: the widget rebuilds on every state.
  PreferencesBloc get watchPreferencesBloc => watch<PreferencesBloc>();
}
