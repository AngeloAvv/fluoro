import 'package:data_fixture_dart/data_fixture_dart.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:fluoro/pages/main/semantics/main_semantics.dart';
import 'package:fluoro/pages/main/widgets/step_indicator.dart';

import '../../../utils/utils.dart';

void main() {
  group('StepIndicator', () {
    late int number;
    late String label;

    setUp(() {
      number = faker.randomGenerator.integer(9, min: 1);
      label = faker.lorem.word();
    });

    testWidgets('exposes its semantics identifier', (tester) async {
      await tester.pumpWidget(
        TestApp(home: StepIndicator(number: number, label: label, active: true)),
      );

      expect(findSemantics(stepIndicator), findsOneWidget);
    });

    testWidgets('shows its number and label', (tester) async {
      await tester.pumpWidget(
        TestApp(home: StepIndicator(number: number, label: label, active: false)),
      );

      expect(find.text('$number'), findsOneWidget);
      expect(find.text(label), findsOneWidget);
    });
  });
}
