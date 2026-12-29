import 'dart:async';

import 'package:flutter_test/flutter_test.dart';
import 'package:material_ui/material_ui.dart';
import 'package:pamm_ui/src/rust/api/commands/pack_sync/workshop_addons.dart';
import 'package:pamm_ui/src/widgets/workshop_addons_notice.dart';

WorkshopAddonNotFound _addon(String name, String id) => WorkshopAddonNotFound(
  name: name,
  packName: 'core',
  workshopId: id,
  url: 'https://steamcommunity.com/sharedfiles/filedetails/?id=$id',
  steamUrl: 'steam://url/CommunityFilePage/$id',
);

void main() {
  final addons = [_addon('@a', '1'), _addon('@b', '2'), _addon('@c', '3')];

  Future<void> pumpButton(
    WidgetTester tester,
    Future<void> Function({required String workshopId}) subscribe,
  ) => tester.pumpWidget(
    MaterialApp(
      home: Scaffold(
        body: SubscribeAllButton(addons: addons, subscribe: subscribe),
      ),
    ),
  );

  testWidgets('subscribes to one addon at a time, in order', (tester) async {
    final calls = <String>[];
    final pending = <Completer<void>>[];
    await pumpButton(tester, ({required workshopId}) {
      calls.add(workshopId);
      pending.add(Completer<void>());
      return pending.last.future;
    });

    await tester.tap(find.text('Subscribe to all'));
    await tester.pump();
    expect(calls, ['1']);
    expect(find.text('Subscribing to @a (1 of 3)…'), findsOneWidget);

    // Disabled while subscribing.
    await tester.tap(find.text('Subscribe to all'));
    await tester.pump();
    expect(calls, ['1']);

    pending[0].complete();
    await tester.pump();
    expect(calls, ['1', '2']);

    pending[1].complete();
    await tester.pump();
    pending[2].complete();
    await tester.pump();
    expect(calls, ['1', '2', '3']);
    expect(find.textContaining('Subscribed.'), findsOneWidget);
  });

  testWidgets('stops at the first failure and can be retried', (tester) async {
    final calls = <String>[];
    var fail = true;
    await pumpButton(tester, ({required workshopId}) async {
      calls.add(workshopId);
      if (fail && workshopId == '2') throw 'no steam';
    });

    await tester.tap(find.text('Subscribe to all'));
    await tester.pumpAndSettle();
    expect(calls, ['1', '2']);
    expect(find.text('Failed to subscribe to @b: no steam'), findsOneWidget);

    fail = false;
    calls.clear();
    await tester.tap(find.text('Subscribe to all'));
    await tester.pumpAndSettle();
    expect(calls, ['1', '2', '3']);
    expect(find.textContaining('Subscribed.'), findsOneWidget);
  });
}
