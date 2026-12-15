import 'package:mockito/annotations.dart';
import 'package:talker/talker.dart';


@GenerateMocks([], customMocks: [
  MockSpec<Talker>(unsupportedMembers: {#configure}),
])
void main() {}
