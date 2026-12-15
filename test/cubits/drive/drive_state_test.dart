import 'package:fluoro/cubits/drive/drive_cubit.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:flutter_test/flutter_test.dart';

import '../../fixtures/models/drive/drive_fixture_factory.dart';

void main() {
  group('DriveStateDrives', () {
    late List<Drive> drives;

    setUp(() {
      drives = DriveFixture.factory().makeMany(3);
    });

    test('holds the Drives that were listed', () {
      expect(DriveState.watched(drives).drives, drives);
    });

    test(
      'holds none until they are listed, when there are none or on error',
      () {
        for (final state in [
          const DriveState.initial(),
          const DriveState.watching(),
          const DriveState.empty(),
          DriveState.errorWatching(GenericError()),
        ]) {
          expect(state.drives, isEmpty);
        }
      },
    );
  });
}
