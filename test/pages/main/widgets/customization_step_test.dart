import 'package:fluent_ui/fluent_ui.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/models/regional_settings/regional_settings.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/customization_step.dart';

import '../../../utils/utils.dart';

void main() {
  late List<Customization> changes;

  Future<void> pump(
    WidgetTester tester, {
    Customization customization = const Customization(),
    bool enabled = true,
    RegionalSettings? regionalSettings,
  }) async {
    await tester.pumpWidget(
      TestApp(
        localizationsEnabled: true,
        home: SingleChildScrollView(
          child: CustomizationStep(
            customization: customization,
            regionalSettings: regionalSettings,
            onChanged: enabled ? changes.add : null,
          ),
        ),
      ),
    );
    await tester.pumpAndSettle();
  }

  Future<void> tapLabel(WidgetTester tester, String label) async {
    await tester.tap(find.text(label));
    await tester.pumpAndSettle();
  }

  setUp(() {
    changes = [];
  });

  group('CustomizationStep', () {
    testWidgets('exposes its semantics identifiers, title and every option', (
      tester,
    ) async {
      await pump(tester);

      for (final identifier in [
        customizationStep,
        removeRequirementsCheckbox,
        removeOnlineAccountCheckbox,
        skipPrivacyQuestionsCheckbox,
        disableBitLockerCheckbox,
        createLocalAccountCheckbox,
      ]) {
        expect(findSemantics(identifier), findsOneWidget, reason: identifier);
      }
      expect(find.text('Customize Windows Setup'), findsOneWidget);
      expect(
        find.text('Remove the TPM 2.0, Secure Boot and 4 GB RAM requirements'),
        findsOneWidget,
      );
      expect(
        find.text('Remove the online Microsoft account requirement'),
        findsOneWidget,
      );
      expect(
        find.text('Skip the privacy and data collection questions'),
        findsOneWidget,
      );
      expect(
        find.text('Disable automatic BitLocker device encryption'),
        findsOneWidget,
      );
      expect(find.text('Create a local account'), findsOneWidget);
    });

    testWidgets('shows what the Customization holds', (tester) async {
      await pump(
        tester,
        customization: const Customization(
          removeRequirements: false,
          disableBitLocker: true,
        ),
      );

      final boxes = tester
          .widgetList<Checkbox>(find.byType(Checkbox))
          .map((box) => box.checked)
          .toList(growable: false);
      expect(boxes, [false, true, true, true, false]);
    });

    testWidgets('forwards the Customization with the option that was tapped', (
      tester,
    ) async {
      await pump(tester);

      await tapLabel(
        tester,
        'Remove the TPM 2.0, Secure Boot and 4 GB RAM requirements',
      );
      await tapLabel(
        tester,
        'Remove the online Microsoft account requirement',
      );
      await tapLabel(
        tester,
        'Skip the privacy and data collection questions',
      );
      await tapLabel(
        tester,
        'Disable automatic BitLocker device encryption',
      );
      await tapLabel(tester, 'Create a local account');

      expect(changes, [
        const Customization(removeRequirements: false),
        const Customization(removeOnlineAccount: false),
        const Customization(skipPrivacyQuestions: false),
        const Customization(disableBitLocker: true),
        const Customization(createLocalAccount: true),
      ]);
    });

    group('regional settings', () {
      const italian = RegionalSettings(
        language: 'it-IT',
        inputLocale: '0410:00000410',
        timeZone: 'W. Europe Standard Time',
      );

      testWidgets('are not offered when there are none to offer', (
        tester,
      ) async {
        await pump(tester);

        expect(findSemantics(applyRegionalSettingsCheckbox), findsNothing);
        expect(find.text('Use my Windows regional settings'), findsNothing);
      });

      testWidgets('are offered, unchecked, with the values they would apply', (
        tester,
      ) async {
        await pump(tester, regionalSettings: italian);

        expect(findSemantics(applyRegionalSettingsCheckbox), findsOneWidget);
        expect(find.text('Use my Windows regional settings'), findsOneWidget);
        expect(
          find.textContaining(
            'Language it-IT, keyboard 0410:00000410, '
            'time zone W. Europe Standard Time',
          ),
          findsOneWidget,
        );
        expect(
          tester
              .widgetList<Checkbox>(find.byType(Checkbox))
              .map((box) => box.checked),
          [true, true, true, false, false, false],
        );
      });

      testWidgets('show the remembered choice', (tester) async {
        await pump(
          tester,
          regionalSettings: italian,
          customization: const Customization(applyRegionalSettings: true),
        );

        expect(
          tester.widgetList<Checkbox>(find.byType(Checkbox)).map((b) => b.checked),
          [true, true, true, false, false, true],
        );
      });

      testWidgets('forward the Customization with the option turned on', (
        tester,
      ) async {
        await pump(tester, regionalSettings: italian);

        await tapLabel(tester, 'Use my Windows regional settings');

        expect(changes, [const Customization(applyRegionalSettings: true)]);
      });
    });

    testWidgets('has no name field, and so no password field, until asked', (
      tester,
    ) async {
      await pump(tester);

      expect(findSemantics(localAccountNameField), findsNothing);
      expect(find.byType(TextBox), findsNothing);
    });

    testWidgets('shows one name field and no password field for an account', (
      tester,
    ) async {
      await pump(
        tester,
        customization: const Customization(
          createLocalAccount: true,
          localAccountName: 'Ada',
        ),
      );

      expect(findSemantics(localAccountNameField), findsOneWidget);
      expect(find.byType(TextBox), findsOneWidget);
      expect(find.text('Ada'), findsOneWidget);
      expect(
        find.text(
          'No password is set: Windows asks for one the first time this '
          'account signs in.',
        ),
        findsOneWidget,
      );
    });

    testWidgets('forwards the typed name', (tester) async {
      await pump(
        tester,
        customization: const Customization(createLocalAccount: true),
      );

      await tester.enterText(find.byType(TextBox), 'Grace');
      await tester.pumpAndSettle();

      expect(changes.last.localAccountName, 'Grace');
      expect(changes.last.createLocalAccount, isTrue);
    });

    testWidgets('says why a name is not a Windows user name', (tester) async {
      await pump(
        tester,
        customization: const Customization(
          createLocalAccount: true,
          localAccountName: 'a/b',
        ),
      );

      expect(
        find.textContaining('The name cannot contain'),
        findsOneWidget,
      );
    });

    testWidgets('says nothing about a name while no account is created', (
      tester,
    ) async {
      await pump(
        tester,
        customization: const Customization(localAccountName: 'a/b'),
      );

      expect(find.textContaining('The name cannot contain'), findsNothing);
    });

    testWidgets('takes a name that changed from outside', (tester) async {
      await pump(
        tester,
        customization: const Customization(
          createLocalAccount: true,
          localAccountName: 'Ada',
        ),
      );

      await pump(
        tester,
        customization: const Customization(
          createLocalAccount: true,
          localAccountName: 'Grace',
        ),
      );

      expect(find.text('Grace'), findsOneWidget);
    });

    testWidgets('forwards nothing without a callback', (tester) async {
      await pump(tester, enabled: false);

      await tapLabel(tester, 'Create a local account');

      expect(changes, isEmpty);
    });
  });
}
