
import 'package:mockito/annotations.dart';
import 'package:fluoro/services/local/ffi/fluoro_library.dart';
import 'package:talker/talker.dart';


@GenerateMocks([
  FluoroLibrary,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {}
