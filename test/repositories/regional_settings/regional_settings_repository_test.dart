import 'package:fluoro/services/local/regional_settings/regional_settings_service.dart';
import 'package:mockito/annotations.dart';
import 'package:talker/talker.dart';


@GenerateMocks([
  RegionalSettingsService,
], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {}
