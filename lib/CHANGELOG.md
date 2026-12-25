## 2.0.1 (2026-12-25)

### Fixes

#### Bumped bi_fs_rs dependency

Now using a version with features that no longer pulls in dependencies needed for signing PBOs

## 2.0.0 (2026-12-22)

### Breaking Changes

#### Support multiple enabled CDLC

Packs can now enable more than one CDLC at one time. This should load all compatible CDLCs when launching the pack. This
is a breaking change as it changes the file contents of `pack.config.json` and therefore migrates from file layout 4
to 5. While this is backwards compatible, the migration is irreversible.

### Features

#### Added ability to disable addons

Required addons can now be disabled via the CLI and UI. This setting can be ignored by using the
`--do-not-honor-user-settings` or `-d` flags via the cli or ticking the same checkbox in the UI (only visible when mission
maker mode
is on)

#### Added ability to hide packs

Hidden packs will not be displayed to users by default. In the cli the `--show-all` flag can be used to display hidden
packs.
In the UI the hidden packs are shown when the mission maker mode is enabled.

#### Added repo wide launch params

Repo wide launch parameters can now be set. In the UI this can be found in the repo settings.

### Fixes

#### Lowered MAX_RANGES_PER_REQUEST

This should fix pipe errors when downloading PBOs with lots of changes
