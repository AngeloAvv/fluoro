import 'package:mockito/annotations.dart';
import 'package:fluoro/services/local/image/image_picker_service.dart';
import 'package:fluoro/services/local/image/image_service.dart';
import 'package:talker/talker.dart';


@GenerateMocks([
  ImageService,
  ImagePickerService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {}
