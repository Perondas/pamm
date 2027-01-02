import 'dart:async';

import 'package:flutter/cupertino.dart';
import 'package:pamm_ui/src/models/repo_with_path.dart';
import 'package:pamm_ui/src/rust/api/commands/load_repo.dart';
import 'package:pamm_ui/src/rust/api/commands/sync_config.dart';
import 'package:pamm_ui/src/rust/api/commands/user_repo_settings/load_settings.dart';

class RepoStateManager with ChangeNotifier {
  final String repoPath;
  RepoWithPath? repoState;
  bool isConfigUpToDate = true;
  String? configLoadError;
  String? configUpdateError;

  bool get hasError => configLoadError != null || configUpdateError != null;

  bool get doneLoading => hasError || repoState != null;

  RepoStateManager(this.repoPath) {
    _loadRepoState();
  }

  Future<void> reLoad() async {
    try {
      var repo = await loadRepo(repoPath: repoPath);
      var settings = await loadSettings(repoPath: repoPath);
      repoState = RepoWithPath(repo, settings, repoPath);
      configLoadError = null;
      notifyListeners();
    } catch (e) {
      repoState = null;
      configLoadError = "Failed to load repo at $repoPath: $e";
      notifyListeners();
      return;
    }
  }

  Future<void> _loadRepoState() async {
    try {
      var repo = await loadRepo(repoPath: repoPath);
      var settings = await loadSettings(repoPath: repoPath);
      repoState = RepoWithPath(repo, settings, repoPath);
      configLoadError = null;
      notifyListeners();
    } catch (e) {
      repoState = null;
      configLoadError = "Failed to load repo at $repoPath: $e";
      notifyListeners();
      return;
    }

    _checkForConfigUpdates();
  }

  Future<void> _checkForConfigUpdates() async {
    try {
      var repo = await syncConfig(repoPath: repoPath);
      isConfigUpToDate = true;
      configUpdateError = null;
      var settings = await loadSettings(repoPath: repoPath);
      var newState = RepoWithPath(repo, settings, repoPath);
      // Only update the state if it has changed to avoid unnecessary rebuilds.
      if (newState != repoState) {
        repoState = newState;
        notifyListeners();
      }
    } catch (e) {
      configUpdateError =
          "Failed to check for config updates for repo at $repoPath: $e";
      notifyListeners();
    }
  }
}
