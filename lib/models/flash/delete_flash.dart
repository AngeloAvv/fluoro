import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/models/drive/drive.dart';

part 'delete_flash.freezed.dart';

/// Operation model: cancel the running Flash onto [drive]. The Drive is left as the Flash
/// found it half way, and nothing is done to repair it.
@freezed
abstract class DeleteFlash with _$DeleteFlash {
  const DeleteFlash._();

  const factory DeleteFlash({required Drive drive}) = _DeleteFlash;
}
