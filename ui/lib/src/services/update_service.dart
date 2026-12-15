import 'dart:convert';

import 'package:material_ui/material_ui.dart';
import 'package:http/http.dart' as http;
import 'package:package_info_plus/package_info_plus.dart';
import 'package:pamm_ui/main.dart';
import 'package:url_launcher/url_launcher.dart';
import 'package:version/version.dart';

// lib, cli and ui are released separately, so the latest release of the repo is
// not necessarily one of the UI.
const releasesUrl =
    "https://api.github.com/repos/perondas/pamm/releases?per_page=100";

const uiTagPrefix = "ui/v";

/// The newest published UI release in a GitHub release listing, or null if
/// there is none.
({Version version, String url})? latestUiRelease(List<dynamic> releases) {
  ({Version version, String url})? latest;

  for (final release in releases.cast<Map<String, dynamic>>()) {
    final tag = release['tag_name'] as String;
    if (!tag.startsWith(uiTagPrefix) ||
        release['draft'] == true ||
        release['prerelease'] == true) {
      continue;
    }

    final version = Version.parse(tag.substring(uiTagPrefix.length));
    if (latest == null || version > latest.version) {
      latest = (version: version, url: release['html_url'] as String);
    }
  }

  return latest;
}

Future<void> checkForUpdates() async {
  var packageInfo = await PackageInfo.fromPlatform();

  var cleanedVersion = Version.parse(packageInfo.version.replaceAll("v", ""));

  var response = await http.get(Uri.parse(releasesUrl));

  if (response.statusCode != 200) {
    debugPrint("Failed to check for updates: ${response.statusCode}");
    return;
  }

  final latest = latestUiRelease(json.decode(response.body) as List<dynamic>);

  if (latest != null && latest.version > cleanedVersion) {
    showDialog(
      context: NavigationService.navigatorKey.currentContext!,
      builder: (context) => AlertDialog(
        title: Text("Update Available"),
        content: Text(
          "A new version of PAMM is available. Would you like to download it?",
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.of(context).pop(),
            child: Text("Later"),
          ),
          TextButton(
            onPressed: () {
              Navigator.of(context).pop();
              launchUrl(Uri.parse(latest.url));
            },
            child: Text("Go to release page"),
          ),
        ],
      ),
    );
  }
}
