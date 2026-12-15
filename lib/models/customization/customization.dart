import 'package:freezed_annotation/freezed_annotation.dart';
import 'package:fluoro/models/customization/enums/local_account_name_error.dart';

part 'customization.freezed.dart';

const _maxAccountNameLength = 20;

const _forbiddenAccountNameCharacters = '"/\\[]:;|=,+*?<>@';

const _reservedAccountNames = {
  'administrator',
  'guest',
  'defaultaccount',
  'wdagutilityaccount',
  'system',
  'none',
};

/// What the user changes in Windows Setup when flashing a Windows installer. On the first run,
/// the requirements, the online account and the privacy questions are removed; the local account
/// and BitLocker are left alone.
@freezed
abstract class Customization with _$Customization {
  const Customization._();

  const factory Customization({
    /// Setup no longer stops on the TPM 2.0, Secure Boot and 4 GB RAM requirements.
    @Default(true) bool removeRequirements,

    /// Setup no longer insists on an online Microsoft account.
    @Default(true) bool removeOnlineAccount,

    /// Windows no longer asks the privacy and data collection questions on first start.
    @Default(true) bool skipPrivacyQuestions,

    /// Windows no longer turns on BitLocker device encryption by itself.
    @Default(false) bool disableBitLocker,

    /// A local account is created, without a password: Windows asks for one at first sign-in.
    @Default(false) bool createLocalAccount,

    /// The name of that account. Remembered even while [createLocalAccount] is off.
    @Default('') String localAccountName,

    /// The new installation takes the language, keyboard and time zone of the Windows user
    /// running Fluoro. Only offered on a Windows host; the values are read when flashing.
    @Default(false) bool applyRegionalSettings,
  }) = _Customization;

  /// What is wrong with [localAccountName] as a Windows user name, `null` when it is fine.
  LocalAccountNameError? get localAccountNameError {
    final name = localAccountName;
    if (name.isEmpty) {
      return LocalAccountNameError.empty;
    }
    if (name.runes.length > _maxAccountNameLength) {
      return LocalAccountNameError.tooLong;
    }
    if (name.runes.any(
      (rune) =>
          rune < 0x20 ||
          rune == 0x7f ||
          _forbiddenAccountNameCharacters.contains(String.fromCharCode(rune)),
    )) {
      return LocalAccountNameError.forbiddenCharacter;
    }
    if (name.startsWith(' ') || name.endsWith(' ') || name.endsWith('.')) {
      return LocalAccountNameError.badEdges;
    }
    if (_reservedAccountNames.contains(name.toLowerCase())) {
      return LocalAccountNameError.reserved;
    }

    return null;
  }

  /// Every option in use can be applied: the local account, when asked for, has a valid name.
  bool get isValid => !createLocalAccount || localAccountNameError == null;

  /// The name of the account to create, `null` when none is.
  String? get accountToCreate => createLocalAccount ? localAccountName : null;

  /// No option is in use: flashing it leaves the installer as it is.
  bool get isStock =>
      this == stock.copyWith(localAccountName: localAccountName);

  /// No option is in use where the regional settings are offered only if
  /// [regionalSettingsOffered]: a remembered regional settings choice does not count on a host
  /// that cannot apply it.
  bool isStockWhere({required bool regionalSettingsOffered}) => copyWith(
    applyRegionalSettings: applyRegionalSettings && regionalSettingsOffered,
  ).isStock;

  /// The same Customization with every option off: a stock installer.
  Customization get stock => const Customization(
    removeRequirements: false,
    removeOnlineAccount: false,
    skipPrivacyQuestions: false,
    disableBitLocker: false,
    createLocalAccount: false,
    applyRegionalSettings: false,
  );
}
