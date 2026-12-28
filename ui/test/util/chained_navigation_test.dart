import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:pamm_ui/src/util/chained_navigation.dart';

void main() {
  late bool closed;

  Future<void> openFirst(WidgetTester tester) async {
    closed = false;
    await tester.pumpWidget(
      MaterialApp(
        home: Builder(
          builder: (context) => TextButton(
            onPressed: () async {
              await pushChained(
                context,
                (context) => Column(
                  children: [
                    TextButton(
                      onPressed: () => replaceChained(
                        context,
                        (context) => TextButton(
                          onPressed: () => Navigator.of(context).pop(),
                          child: const Text('close second'),
                        ),
                      ),
                      child: const Text('replace'),
                    ),
                    TextButton(
                      onPressed: () => Navigator.of(context).pop(),
                      child: const Text('close first'),
                    ),
                  ],
                ),
              );
              closed = true;
            },
            child: const Text('open'),
          ),
        ),
      ),
    );
    await tester.tap(find.text('open'));
    await tester.pumpAndSettle();
  }

  testWidgets('waits for the replacement to close', (tester) async {
    await openFirst(tester);
    await tester.tap(find.text('replace'));
    await tester.pumpAndSettle();
    expect(find.text('close second'), findsOneWidget);
    expect(closed, isFalse);

    await tester.tap(find.text('close second'));
    await tester.pumpAndSettle();
    expect(closed, isTrue);
  });

  testWidgets('completes when closed without a replacement', (tester) async {
    await openFirst(tester);
    expect(closed, isFalse);

    await tester.tap(find.text('close first'));
    await tester.pumpAndSettle();
    expect(closed, isTrue);
  });
}
