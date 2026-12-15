import 'package:freezed_annotation/freezed_annotation.dart';

part 'get_regional_settings.freezed.dart';

/// Operation model: read the regional settings of the current Windows user.
@freezed
abstract class GetRegionalSettings with _$GetRegionalSettings {
  const GetRegionalSettings._();

  const factory GetRegionalSettings() = _GetRegionalSettings;
}
