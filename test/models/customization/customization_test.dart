import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/customization/enums/local_account_name_error.dart';

void main() {
  group('Customization', () {
    test('starts with requirements, online account and privacy on', () {
      const customization = Customization();

      expect(customization.removeRequirements, isTrue);
      expect(customization.removeOnlineAccount, isTrue);
      expect(customization.skipPrivacyQuestions, isTrue);
    });

    test('starts with the local account and BitLocker off', () {
      const customization = Customization();

      expect(customization.createLocalAccount, isFalse);
      expect(customization.disableBitLocker, isFalse);
      expect(customization.localAccountName, isEmpty);
    });

    test('leaves the regional settings to Setup until asked', () {
      expect(const Customization().applyRegionalSettings, isFalse);
    });

    test('changes one option and keeps the others', () {
      final customization = const Customization().copyWith(
        removeRequirements: false,
      );

      expect(customization, const Customization(removeRequirements: false));
    });

    test('stock has every option off', () {
      final stock = const Customization().stock;

      expect(stock.removeRequirements, isFalse);
      expect(stock.removeOnlineAccount, isFalse);
      expect(stock.skipPrivacyQuestions, isFalse);
      expect(stock.disableBitLocker, isFalse);
      expect(stock.createLocalAccount, isFalse);
      expect(
        const Customization(applyRegionalSettings: true)
            .stock
            .applyRegionalSettings,
        isFalse,
      );
    });

    group('accountToCreate', () {
      test('is the name when the account is asked for', () {
        const customization = Customization(
          createLocalAccount: true,
          localAccountName: 'Ada',
        );

        expect(customization.accountToCreate, 'Ada');
      });

      test('is null when it is not, even with a remembered name', () {
        const customization = Customization(localAccountName: 'Ada');

        expect(customization.accountToCreate, isNull);
      });
    });

    group('localAccountNameError', () {
      const cases = <String, LocalAccountNameError?>{
        'Ada': null,
        'ada lovelace': null,
        'user.name': null,
        'Ünïcode': null,
        'twenty-chars-exactly': null,
        '': LocalAccountNameError.empty,
        'a-name-over-twenty-characters': LocalAccountNameError.tooLong,
        'a/b': LocalAccountNameError.forbiddenCharacter,
        r'a\b': LocalAccountNameError.forbiddenCharacter,
        'a"b': LocalAccountNameError.forbiddenCharacter,
        'a@b': LocalAccountNameError.forbiddenCharacter,
        'a\tb': LocalAccountNameError.forbiddenCharacter,
        ' ada': LocalAccountNameError.badEdges,
        'ada ': LocalAccountNameError.badEdges,
        'ada.': LocalAccountNameError.badEdges,
        '...': LocalAccountNameError.badEdges,
        'Administrator': LocalAccountNameError.reserved,
        'GUEST': LocalAccountNameError.reserved,
      };

      for (final MapEntry(key: name, value: error) in cases.entries) {
        test('"$name" is ${error ?? 'valid'}', () {
          expect(
            Customization(localAccountName: name).localAccountNameError,
            error,
          );
        });
      }
    });

    group('isStockWhere', () {
      const regionalOnly = Customization(
        removeRequirements: false,
        removeOnlineAccount: false,
        skipPrivacyQuestions: false,
        applyRegionalSettings: true,
      );

      test('ignores regional settings that are not offered', () {
        expect(
          regionalOnly.isStockWhere(regionalSettingsOffered: false),
          isTrue,
        );
      });

      test('counts regional settings that are offered', () {
        expect(
          regionalOnly.isStockWhere(regionalSettingsOffered: true),
          isFalse,
        );
      });
    });

    group('isStock', () {
      test('is true with every option off, whatever name is remembered', () {
        expect(
          const Customization(localAccountName: 'Ada').stock.isStock,
          isTrue,
        );
      });

      test('is false as soon as one option is in use', () {
        expect(const Customization().isStock, isFalse);
        expect(
          const Customization().stock.copyWith(disableBitLocker: true).isStock,
          isFalse,
        );
        expect(
          const Customization().stock
              .copyWith(applyRegionalSettings: true)
              .isStock,
          isFalse,
        );
      });
    });

    group('isValid', () {
      test('ignores the name while no account is created', () {
        expect(const Customization(localAccountName: 'a/b').isValid, isTrue);
      });

      test('needs a valid name once an account is created', () {
        expect(const Customization(createLocalAccount: true).isValid, isFalse);
        expect(
          const Customization(
            createLocalAccount: true,
            localAccountName: 'Ada',
          ).isValid,
          isTrue,
        );
      });
    });
  });
}
