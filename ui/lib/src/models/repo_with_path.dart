import 'package:pamm_ui/src/rust/api/commands/init_from_remote.dart';
import 'package:pamm_ui/src/rust/api/commands/user_repo_settings.dart';

class RepoWithPath {
  final RepoConfig repo;
  final FlutterRepoUserSettings settings;
  final String path;

  RepoWithPath(this.repo, this.settings, this.path);

  @override
  int get hashCode => repo.hashCode ^ settings.hashCode ^ path.hashCode;

  @override
  bool operator ==(Object other) {
    return identical(this, other) ||
        other is RepoWithPath &&
            repo == other.repo &&
            settings == other.settings &&
            path == other.path;
  }
}
