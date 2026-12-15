part of 'customization_bloc.dart';

@freezed
sealed class CustomizationEvent with _$CustomizationEvent {
  const factory CustomizationEvent.get(GetCustomization params) =
      GetCustomizationEvent;

  const factory CustomizationEvent.edit(EditCustomization params) =
      EditCustomizationEvent;
}
