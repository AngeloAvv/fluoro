import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/models/customization/customization.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/customization_recap.dart';

import '../../../utils/utils.dart';

void main() {
  group('CustomizationRecap', () {
    Future<void> pump(
      WidgetTester tester,
      Customization customization, {
      bool regionalSettingsOffered = false,
    }) async {
      await tester.pumpWidget(
        TestApp(
          localizationsEnabled: true,
          home: CustomizationRecap(
            customization: customization,
            regionalSettingsOffered: regionalSettingsOffered,
          ),
        ),
      );
      await tester.pumpAndSettle();
    }

    testWidgets('exposes its semantics identifier', (tester) async {
      await pump(tester, const Customization());

      expect(findSemantics(customizationRecap), findsOneWidget);
    });

    testWidgets('lists the options of the first run', (tester) async {
      await pump(tester, const Customization());

      expect(find.text('Customization'), findsOneWidget);
      expect(find.textContaining('TPM 2.0'), findsOneWidget);
      expect(find.textContaining('online Microsoft account'), findsOneWidget);
      expect(find.textContaining('privacy'), findsOneWidget);
      expect(find.textContaining('BitLocker'), findsNothing);
      expect(find.textContaining('Local account'), findsNothing);
      expect(find.textContaining('stays stock'), findsNothing);
    });

    testWidgets('lists BitLocker and the local account with its name', (
      tester,
    ) async {
      await pump(
        tester,
        const Customization(
          disableBitLocker: true,
          createLocalAccount: true,
          localAccountName: 'Ada',
        ),
      );

      expect(find.textContaining('BitLocker'), findsOneWidget);
      expect(find.text('Local account: Ada'), findsOneWidget);
    });

    testWidgets('lists the regional settings only where they are offered', (
      tester,
    ) async {
      const customization = Customization(applyRegionalSettings: true);

      await pump(tester, customization);
      expect(find.textContaining('regional settings'), findsNothing);

      await pump(tester, customization, regionalSettingsOffered: true);
      expect(find.textContaining('regional settings'), findsOneWidget);
    });

    testWidgets('says so when nothing is selected', (tester) async {
      await pump(tester, const Customization().stock);

      expect(find.textContaining('stays stock'), findsOneWidget);
    });

    testWidgets(
      'says nothing is selected when only regional settings that are not offered are',
      (tester) async {
        await pump(
          tester,
          const Customization().stock.copyWith(applyRegionalSettings: true),
        );

        expect(find.textContaining('regional settings'), findsNothing);
        expect(find.textContaining('stays stock'), findsOneWidget);
      },
    );
  });
}
