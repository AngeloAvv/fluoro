import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:fluent_ui/fluent_ui.dart';
import 'package:fluoro/blocs/preferences/preferences_bloc.dart';
import 'package:fluoro/errors/generic_error.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  group('PreferencesStateVerifyAfterFlash', () {
    test('is what was fetched', () {
      final verify = faker.randomGenerator.boolean();

      expect(
        PreferencesState.fetched(
          theme: faker.randomGenerator.element(ThemeMode.values),
          verifyAfterFlash: verify,
        ).verifyAfterFlash,
        verify,
      );
    });

    test('is on until the preference is read, or when it cannot be', () {
      for (final state in [
        const PreferencesState.initial(),
        const PreferencesState.fetching(),
        PreferencesState.errorFetching(GenericError()),
      ]) {
        expect(state.verifyAfterFlash, isTrue);
      }
    });
  });
}
