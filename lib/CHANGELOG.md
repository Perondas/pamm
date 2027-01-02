## 4.0.0 (2027-01-02)

### Breaking Changes

#### Add Workshop addon subscription support

The library now provides a new public `subscribe_to_item` API for subscribing to Steam Workshop addons by published file ID.

`PackAddon::workshop_id` exposes the numeric Steam Workshop ID for Workshop-backed addons, and client builds include the Steamworks dependency required for subscription callbacks.

This is a breaking change for consumers that use the platform APIs: the entire `platform` module is now gated behind the `client` feature. Code using `platform`, including platform-specific Steam and Proton modules, must enable `client` explicitly. Several client-only addon and pack-reading modules have also been gated behind the same feature.

## 3.0.0 (2026-12-28)

### Breaking Changes

#### Removed `PackDiff::write_checksum_index_to_fs`

Applying a diff already stores the checksums. Use `PackIndex::write_checksum_index_to_fs` to write them yourself.

#### User settings can be ignored selectively

Launching can now ignore only the enabled optionals, the externals or the disabled addons, instead of always all of
them. In the cli use the `--ignore-optionals`, `--ignore-externals` and `--ignore-disabled-addons` flags.
In the UI there is a checkbox for each when the mission maker mode is enabled. Ignoring everything at once still works as
before.

### Features

#### Replace files on symlink

When pamm tries to create a symlink, it will now replace any existing file at the link path if the file has the same
content as the target. This is useful for cases where a file was previously created at the link path, but now we want to
replace it with a symlink to the target.

### Fixes

#### Disabled addons no longer break quick check

Fixed a bug where having any addon disabled would cause the quick check to fail, even if all enabled addons were up to
date.

#### Failed syncs are reported as out of date

The expected checksums are now stored after a sync has been applied instead of before, so a pack whose download failed is
no longer reported as up to date.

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
