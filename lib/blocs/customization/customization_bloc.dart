import 'dart:async';

import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_bloc/flutter_bloc.dart';
import 'package:flutter_essentials_kit/flutter_essentials_kit.dart';
import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/customization/edit_customization.dart';
import 'package:fluoro/models/customization/get_customization.dart';
import 'package:fluoro/repositories/customization_repository.dart';

part 'customization_bloc.freezed.dart';
part 'customization_event.dart';
part 'customization_state.dart';

/// The CustomizationBloc: what the user changes in Windows Setup, remembered across launches.
class CustomizationBloc({
  required final CustomizationRepository _customizationRepository,
}) extends Bloc<CustomizationEvent, CustomizationState> {
  this : super(const CustomizationState.initial()) {
    on<GetCustomizationEvent>(_onGet);
    on<EditCustomizationEvent>(_onEdit);
  }

  /// Method used to add the [GetCustomizationEvent] event
  void get(GetCustomization params) => add(CustomizationEvent.get(params));

  /// Method used to add the [EditCustomizationEvent] event
  void edit(EditCustomization params) => add(CustomizationEvent.edit(params));

  FutureOr<void> _onGet(
    GetCustomizationEvent event,
    Emitter<CustomizationState> emit,
  ) async {
    emit(const CustomizationState.getting());

    try {
      final customization = await _customizationRepository.get(event.params);

      emit(CustomizationState.got(customization));
    } on LocalizedError catch (error) {
      emit(CustomizationState.errorGetting(error));
    } catch (_) {
      emit(CustomizationState.errorGetting(GenericError()));
    }
  }

  FutureOr<void> _onEdit(
    EditCustomizationEvent event,
    Emitter<CustomizationState> emit,
  ) async {
    emit(CustomizationState.editing(event.params.customization));

    try {
      final customization = await _customizationRepository.edit(event.params);

      emit(CustomizationState.edited(customization));
    } on LocalizedError catch (error) {
      emit(CustomizationState.errorEditing(error));
      emit(CustomizationState.edited(event.params.customization));
    } catch (_) {
      emit(CustomizationState.errorEditing(GenericError()));
      emit(CustomizationState.edited(event.params.customization));
    }
  }
}

extension CustomizationBlocExtension on BuildContext {
  /// Extension method used to get the [CustomizationBloc] instance
  CustomizationBloc get customizationBloc => read<CustomizationBloc>();

  /// Extension method used to watch the [CustomizationBloc] instance: the widget rebuilds on every state.
  CustomizationBloc get watchCustomizationBloc => watch<CustomizationBloc>();
}
