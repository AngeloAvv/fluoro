import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluoro/models/flash/delete_flash.dart';

import '../drive/drive_fixture_factory.dart';

extension DeleteFlashFixture on DeleteFlash {
  static DeleteFlashFixtureFactory factory() => DeleteFlashFixtureFactory();
}

class DeleteFlashFixtureFactory extends FixtureFactory<DeleteFlash> {
  @override
  FixtureDefinition<DeleteFlash> definition() => define(
        (faker, [int index = 0]) => DeleteFlash(
          drive: DriveFixture.factory().makeSingle(),
        ),
      );
}
