# pamm_lib

The core library of [pamm](https://github.com/Perondas/pamm), an Arma 3 mod manager for communities that host their
own mods. It contains everything the pamm CLI and GUI have in common: building a mod repository, syncing it over
HTTP, and launching the game with it.

If you just want to manage mods, use the [CLI or GUI](https://github.com/Perondas/pamm/releases) instead.

## Installation

```toml
[dependencies]
pamm_lib = { version = "1", features = ["client"] }
```

No features are enabled by default, so pick at least one:

| Feature  | Provides |
|---|---|
| `client` | `ClientRepoHandle`: syncing against a remote, launching, and local packs |
| `server` | `ServerRepoHandle`: creating a repo and building it into `www/` |
| `deploy` | Deploying packs to an Arma server. Enables `server` |

The API is async and needs a [tokio](https://tokio.rs) runtime.

## Usage

Everything starts from a repo handle. With both `client` and `server` enabled, `RepoHandle::open` detects which kind
of repo a folder holds.

### Syncing and launching a pack

Requires the `client` feature.

```rust,no_run
use pamm_lib::application::pack::launch::launch_pack::{LaunchMode, LaunchParams};
use pamm_lib::application::pack::sync::config_sync_interactor::DummyConfigSyncInteractor;
use pamm_lib::application::repo::client::ClientRepoHandle;
use pamm_lib::domain::pack::pack_user_settings::IgnoredUserSettings;
use pamm_lib::infrastructure::progress::progress_reporter::NoopProgressReporter;
use std::path::Path;
use url::Url;

async fn sync_and_launch() -> anyhow::Result<()> {
    // Creates the repo in a new folder inside `mods`.
    // Use `ClientRepoHandle::open` for a repo that already exists.
    let remote = Url::parse("https://mods.example.com/")?;
    let mut repo = ClientRepoHandle::init_from_remote(Path::new("mods"), &remote).await?;

    // Pick up packs that were added to or removed from the remote.
    repo.sync_repo_config(&DummyConfigSyncInteractor).await?;

    // Compare the pack and its parents with the remote, then download what changed.
    let diffs = repo
        .get_pack_and_parents_diffs("main", NoopProgressReporter, false)
        .await?;
    if diffs.iter().any(|diff| diff.has_changes()) {
        repo.apply_pack_and_parents_diffs(NoopProgressReporter, diffs)
            .await?;
    }

    repo.launch_pack("main", &LaunchParams::new(LaunchMode::Steam, IgnoredUserSettings::NONE))
        .await?;
    Ok(())
}
```

`DummyConfigSyncInteractor` agrees to delete the local files of packs that were removed from the remote. Implement
`ConfigSyncInteractor` to ask the user instead, and `ProgressReporter` to show progress.

### Building a repo

Requires the `server` feature.

```rust,no_run
use pamm_lib::application::pack::build::{BuildMode, BuildOptions};
use pamm_lib::application::repo::server::ServerRepoHandle;
use pamm_lib::infrastructure::progress::progress_reporter::NoopProgressReporter;
use std::path::Path;

async fn build() -> anyhow::Result<()> {
    let repo = ServerRepoHandle::open(Path::new("/srv/arma-mods")).await?;

    let options = BuildOptions {
        mode: BuildMode::Symlink,
        force_refresh: false,
    };
    let report = repo.build(options, NoopProgressReporter).await?;

    println!("Built {} files", report.files_materialized);
    Ok(())
}
```

Serve the resulting `www/` folder with any web server that supports multiple range requests. See
[Hosting a repo](https://github.com/Perondas/pamm#hosting-a-repo) for the repo layout.

## Modules

- `application`: the operations on repos, packs and addons
- `domain`: configs, user settings, indexes and diffs
- `infrastructure`: file system, HTTP, serialization and progress reporting
- `platform`: finding Steam, Arma 3 and the workshop folder, and running programs through Proton on Linux

## License

[GPL-3.0-only](https://github.com/Perondas/pamm/blob/main/LICENSE)
