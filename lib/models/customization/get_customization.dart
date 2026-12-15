import 'package:freezed_annotation/freezed_annotation.dart';

part 'get_customization.freezed.dart';

/// Operation model: read the Customization the user chose in earlier launches.
@freezed
abstract class GetCustomization with _$GetCustomization {
  const GetCustomization._();

  const factory GetCustomization() = _GetCustomization;
}
