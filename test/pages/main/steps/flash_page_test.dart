import 'package:bloc_test/bloc_test.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/blocs/image/image_bloc.dart';
import 'package:fluoro/cubits/flash/flash_cubit.dart';
import 'package:fluoro/errors/flash_error.dart';
import 'package:fluoro/features/routing/app_router.dart';
import 'package:fluoro/models/drive/drive.dart';
import 'package:fluoro/models/flash/delete_flash.dart';
import 'package:fluoro/models/flash/flash_phase.dart';
import 'package:fluoro/models/flash/flash_progress.dart';
import 'package:fluoro/models/image/image.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/step_indicator.dart';
import 'package:mocktail/mocktail.dart';

import '../../../fixtures/models/drive/drive_fixture_factory.dart';
import '../../../fixtures/models/image/image_fixture_factory.dart';
import '../../../utils/main_flow_mocks.dart';
import '../../../utils/main_test_router.dart';
import '../../../utils/utils.dart';

void main() {
  late MainFlowMocks mocks;

  late Image image;
  late Drive drive;

  setUp(() {
    mocks = MainFlowMocks();

    image = ImageFixture.factory().makeSingle();
    drive = DriveFixture.factory().makeSingle();
    whenListen(
      mocks.image,
      const Stream<ImageState>.empty(),
      initialState: ImageState.picked(image),
    );
  });

  Future<void> pumpFlashPage(WidgetTester tester, FlashState state) async {
    whenListen(
      mocks.flash,
      const Stream<FlashState>.empty(),
      initialState: state,
    );

    await pumpSteps(
      tester,
      steps: const [ImageRoute(), DriveRoute(), FlashRoute()],
      providers: mocks.providers,
      settle: state is! CreatingFlashState && state is! ProgressedFlashState,
    );
  }

  List<String> activeSteps(WidgetTester tester) => tester
      .widgetList<StepIndicator>(find.byType(StepIndicator))
      .where((step) => step.active)
      .map((step) => step.label)
      .toList(growable: false);

  group('FlashPage', () {
    testWidgets('shows the progress of the running Flash', (tester) async {
      await pumpFlashPage(
        tester,
        FlashState.progressed(
          drive,
          const FlashProgress(
            phase: FlashPhase.writing,
            bytesDone: 50,
            bytesTotal: 100,
            elapsed: Duration(seconds: 1),
          ),
        ),
      );

      expect(activeSteps(tester), ['Flash']);
      expect(findSemantics(flashProgressView), findsOneWidget);
      expect(find.text('50%'), findsOneWidget);
    });

    testWidgets('stops the Flash once the user confirmed', (tester) async {
      await pumpFlashPage(tester, FlashState.creating(drive));

      await tester.tap(find.text('Cancel Flash'));
      await tester.pump(const Duration(milliseconds: 500));
      await tester.tap(find.text('Cancel the Flash'));
      await tester.pump(const Duration(milliseconds: 500));

      verify(
        () => mocks.flash.delete(DeleteFlash(drive: drive)),
      ).called(1);
    });

    testWidgets('starts over from the Image step after "Flash another"', (
      tester,
    ) async {
      await pumpFlashPage(tester, const FlashState.created());
      expect(findSemantics(flashSuccessView), findsOneWidget);

      await tester.tap(find.text('Flash another'));
      await tester.pumpAndSettle();

      verify(() => mocks.flash.reset()).called(1);
      expect(activeSteps(tester), ['Image']);
      expect(find.text(image.name), findsOneWidget);
    });

    testWidgets('goes back to the Drive step after a failed Flash', (
      tester,
    ) async {
      await pumpFlashPage(
        tester,
        FlashState.errorCreating(FlashError(FlashErrorReason.accessDenied)),
      );
      expect(findSemantics(flashErrorView), findsOneWidget);

      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();

      verify(() => mocks.flash.reset()).called(1);
      expect(activeSteps(tester), ['Drive']);
    });

    testWidgets('goes back to the Drive step after a cancelled Flash', (
      tester,
    ) async {
      await pumpFlashPage(tester, const FlashState.deleted());
      expect(findSemantics(flashCancelledView), findsOneWidget);

      await tester.tap(find.text('Back'));
      await tester.pumpAndSettle();

      verify(() => mocks.flash.reset()).called(1);
      expect(activeSteps(tester), ['Drive']);
    });
  });
}
