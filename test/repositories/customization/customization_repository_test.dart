import 'package:fluoro/services/local/preferences/preferences_service.dart';
import 'package:mockito/annotations.dart';
import 'package:talker/talker.dart';


@GenerateMocks([
  PreferencesService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {}
