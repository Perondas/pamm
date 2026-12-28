import 'package:flutter_test/flutter_test.dart';
import 'package:pamm_ui/src/models/settings/mm_settings.dart';

void main() {
  test('ignores nothing by default', () {
    expect(MmSettings.fromJson({}).ignoreAll, false);
    expect(MmSettings.fromJson({'honorUserSettings': true}).ignoreAll, false);
  });

  test('migrates the old combined setting', () {
    expect(MmSettings.fromJson({'honorUserSettings': false}).ignoreAll, true);
  });

  test('round trips a partial selection', () {
    final settings = MmSettings.fromJson(
      MmSettings(ignoreExternals: true).toJson(),
    );

    expect(settings.ignoreOptionals, false);
    expect(settings.ignoreExternals, true);
    expect(settings.ignoreDisabledAddons, false);
    expect(settings.ignoreAll, null);
  });
}
