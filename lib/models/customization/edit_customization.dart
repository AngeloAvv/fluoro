import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/models/customization/customization.dart';

part 'edit_customization.freezed.dart';

/// Operation model: remember [customization] as what the user chose.
@freezed
abstract class EditCustomization with _$EditCustomization {
  const EditCustomization._();

  const factory EditCustomization({required Customization customization}) =
      _EditCustomization;
}
