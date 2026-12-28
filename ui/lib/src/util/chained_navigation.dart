import 'package:material_ui/material_ui.dart';

/// Opens a screen and waits until it is closed, including the screen it may
/// have been replaced with through [replaceChained].
///
/// A plain `push` already completes when the screen is replaced.
Future<void> pushChained(BuildContext context, WidgetBuilder builder) async {
  final replacementClosed = await Navigator.of(
    context,
  ).push<Future<void>>(MaterialPageRoute(builder: builder));
  await replacementClosed;
}

/// Replaces the current screen, which was opened with [pushChained].
void replaceChained(BuildContext context, WidgetBuilder builder) {
  final route = MaterialPageRoute<void>(builder: builder);
  Navigator.of(
    context,
  ).pushReplacement<void, Future<void>>(route, result: route.popped);
}
