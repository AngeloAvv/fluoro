import 'package:mockito/annotations.dart';
import 'package:fluoro/services/local/drive/drive_service.dart';
import 'package:talker/talker.dart';


@GenerateMocks([
  DriveService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {}
