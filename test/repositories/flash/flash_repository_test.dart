import 'package:mockito/annotations.dart';
import 'package:fluoro/services/local/flash/flash_service.dart';
import 'package:talker/talker.dart';


@GenerateMocks([
  FlashService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {}
