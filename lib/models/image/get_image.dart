import 'package:freezed_annotation/freezed_annotation.dart';

part 'get_image.freezed.dart';

/// Operation model: get the Image stored at [path].
@freezed
abstract class GetImage with _$GetImage {
  const GetImage._();

  const factory GetImage({required String path}) = _GetImage;
}
