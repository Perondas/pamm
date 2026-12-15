import 'package:flutter_test/flutter_test.dart';
import 'package:pamm_ui/src/services/update_service.dart';

Map<String, dynamic> release(
  String tag, {
  bool draft = false,
  bool prerelease = false,
}) => {
  'tag_name': tag,
  'html_url': 'https://example.com/$tag',
  'draft': draft,
  'prerelease': prerelease,
};

void main() {
  test('picks the newest ui release and ignores other packages', () {
    final latest = latestUiRelease([
      release('cli/v9.0.0'),
      release('lib/v8.0.0'),
      release('ui/v6.2.0'),
      release('ui/v6.10.0'),
      release('v7.0.0'),
    ]);

    expect(latest?.version.toString(), '6.10.0');
    expect(latest?.url, 'https://example.com/ui/v6.10.0');
  });

  test('ignores drafts and prereleases', () {
    final latest = latestUiRelease([
      release('ui/v7.0.0', draft: true),
      release('ui/v6.9.0', prerelease: true),
      release('ui/v6.2.0'),
    ]);

    expect(latest?.version.toString(), '6.2.0');
  });

  test('returns null without a ui release', () {
    expect(latestUiRelease([release('cli/v6.2.0')]), isNull);
  });
}
