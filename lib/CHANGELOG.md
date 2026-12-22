## 2.0.0 (2026-12-22)

### Breaking Changes

#### Support multiple enabled CDLC

This changes the file contents of `pack.config.json` and therefore migrates from file layout 4 to 5. While this is
backwards compatible, the migration is irreversible.

### Features

#### Added ability to hide packs

Hidden packs will not be displayed to users by default. In the cli the `--show-all` flag can be used to display hidden
packs.
In the UI the hidden packs are shown when the mission maker mode is enabled.

#### Added repo wide launch params

Repo wide launch parameters can now be set. In the UI this can be found in the repo settings.

### Fixes

- Lowered MAX_RANGES_PER_REQUEST to fix pipe errors when downloading PBOs with lots of changes
