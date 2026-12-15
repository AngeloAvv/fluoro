part of 'customization_bloc.dart';

@freezed
sealed class CustomizationState with _$CustomizationState {
  const factory CustomizationState.initial() = InitialCustomizationState;

  const factory CustomizationState.getting() = GettingCustomizationState;

  const factory CustomizationState.got(Customization customization) =
      GotCustomizationState;

  const factory CustomizationState.errorGetting(LocalizedError error) =
      ErrorGettingCustomizationState;

  const factory CustomizationState.editing(Customization customization) =
      EditingCustomizationState;

  const factory CustomizationState.edited(Customization customization) =
      EditedCustomizationState;

  const factory CustomizationState.errorEditing(LocalizedError error) =
      ErrorEditingCustomizationState;
}

extension CustomizationStateCustomization on CustomizationState {
  /// What the state knows of the Customization; the first-run defaults until it is read.
  Customization get customization => switch (this) {
    GotCustomizationState(:final customization) ||
    EditingCustomizationState(:final customization) ||
    EditedCustomizationState(:final customization) => customization,
    _ => const Customization(),
  };
}
