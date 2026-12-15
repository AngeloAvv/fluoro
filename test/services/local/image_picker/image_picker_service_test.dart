import 'package:file_selector_platform_interface/file_selector_platform_interface.dart';
import 'package:mockito/annotations.dart';
import 'package:talker/talker.dart';


@GenerateMocks([
  FileSelectorPlatform,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {}
