# Changelog

Up to 6.1.3 the cli and ui were released together under a single `v<version>` tag. Versions that changed nothing for the
cli are left out.

## 6.4.0 (2027-01-02)

### Features

#### Subscribe to missing workshop addons

pamm can now subscribe to the workshop addons of a pack that were not found, instead of only linking to them. In the UI
there is a "Subscribe to all" button below the list of missing addons, the cli asks after a sync. Steam has to be
running, and downloads the addons afterwards.

The Steam API library is now shipped along with pamm. When using the cli from the `.tar.gz` or `.zip` archive, keep it in
the same folder as `pamm_cli`.

## 6.3.0 (2026-12-28)

### Features

#### Replace files on symlink

When pamm tries to create a symlink, it will now replace any existing file at the link path if the file has the same
content as the target. This is useful for cases where a file was previously created at the link path, but now we want to
replace it with a symlink to the target.

#### User settings can be ignored selectively

Launching can now ignore only the enabled optionals, the externals or the disabled addons, instead of always all of
them. In the cli use the `--ignore-optionals`, `--ignore-externals` and `--ignore-disabled-addons` flags.
In the UI there is a checkbox for each when the mission maker mode is enabled. Ignoring everything at once still works as
before.

### Fixes

#### Disabled addons no longer break quick check

Fixed a bug where having any addon disabled would cause the quick check to fail, even if all enabled addons were up to
date.

#### Failed syncs are reported as out of date

The expected checksums are now stored after a sync has been applied instead of before, so a pack whose download failed is
no longer reported as up to date.

#### Index packs after syncing

After a sync has been applied, the changed packs are now indexed again, so the local index matches the files on disk.

## 6.2.0 (2026-12-22)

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

#### Replaced "Launch without optionals" with "Honor user settings"

Now encompasses optionals, disabled addons, and user added externals.

#### Support multiple enabled CDLC

Packs can now enable more than one CDLC at one time. This should load all compatible CDLCs when launching the pack. This
is a breaking change as it changes the file contents of `pack.config.json` and therefore migrates from file layout 4
to 5. While this is backwards compatible, the migration is irreversible.

### Fixes

- Show linux launch hint only on linux platform

#### Addon order now alphabetical

When toggling addons, be they externals, optionals or regular addons, the order is now alphabetical

#### Lowered MAX_RANGES_PER_REQUEST

This should fix pipe errors when downloading PBOs with lots of changes

## 6.1.2 (2026-12-14)

### Fixes

- Fixed network errors when syncing files with a large number of changes

## 6.1.0 (2026-12-09)

### Features

- `deploy` removes keys it linked earlier from the server's `keys` folder before linking the current ones

### Fixes

- Key folders of addons are found regardless of upper and lower case

## 6.0.2 (2026-12-02)

### Fixes

- Fixed patched PBOs missing a padding byte

## 6.0.1 (2026-12-01)

### Fixes

- `deploy` also links the keys of optional addons
- Fixed PBO checksums being read from the wrong position when indexing

## 6.0.0 (2026-11-28)

### Breaking Changes

- Repo layout version 4. Repos from 5.x are migrated automatically and can't be opened by older versions afterwards.
  Repos last opened with a version before 5.0.0 can no longer be migrated, open them with 5.x first

### Features

- Packs can have multiple parents
- `status` shows an overview table of all packs
- Clearer error messages for cache and system time problems

## 5.2.0 (2026-11-22)

### Breaking Changes

- `add-pack` is now `pack add`

### Features

- Packs can include Steam workshop addons, which players subscribe to instead of downloading them from the server
- CDLC compatibility mods are loaded automatically when the player doesn't own the CDLC
- Added `pack clear` to delete the content of a pack from disk

### Fixes

- Fixed the Linux packages

## 5.1.0 (2026-10-28)

### Features

- Packs can require a CDLC, which is loaded on launch and when deploying
- `status <pack>` shows the details of a single pack

## 5.0.0 (2026-10-23)

### Breaking Changes

- Repo layout version 3. Repos are migrated automatically and can't be opened by older versions afterwards

### Features

- Server packs have an `mpmissions` folder, `deploy` links its missions into the server
- Added the `status` command
- Improved logging

### Fixes

- Local packs can be selected as the parent of a new local pack

## 4.8.0 (2026-10-17)

### Features

- Steam workshop addons show up in the external addons automatically

## 4.7.0 (2026-10-11)

### Features

- Faster indexing, syncing and building through async IO

## 4.6.0 (2026-10-11)

### Features

- Launching on Linux through Steam and Proton, with native and Flatpak Steam and any Steam library
- Added the `linux` command, which shows the required Steam setup and can install and launch TeamSpeak, open a file
  browser in the Proton prefix, and stop everything running in it
- The Linux packages include man pages
- Added descriptions to commands and options

## 4.5.2 (2026-09-28)

### Features

- Added `--yes` to the sync commands to skip all prompts

## 4.5.0 (2026-09-11)

### Features

- Mission maker mode: create and remove local packs with `local add` and `local remove`
- Added `launch --no-optionals`

## 4.4.0 (2026-08-15)

### Fixes

- Fixed a conflict when only the upper and lower case of a folder name changed

## 4.3.0 (2026-08-07)

### Features

- Added `launch --launch-type file` to start Arma directly instead of through Steam (Windows only)

## 4.2.0 (2026-07-29)

### Features

- Added `externals remove`

## 4.1.0 (2026-07-26)

### Features

- Repos can define a color, icon and banner, and packs an icon, for the ui to show

### Fixes

- Fixed pack configs being downloaded from the wrong URL

## 4.0.0 (2026-07-10)

### Breaking Changes

- New repo layout (version 2) with one folder per pack. Repos are migrated automatically, servers have to run `build`
  afterwards

### Features

- Added the `deploy` command, which links a pack and its keys into an Arma server, fills in script templates and runs
  post-deploy commands

### Fixes

- New addons are added to the pack config when building

## 3.9.2 (2026-06-25)

### Features

- Smoother download progress

## 3.9.1 (2026-06-09)

### Breaking Changes

- `update` is replaced by `build`, which writes everything clients need to `www/`. Point the web server at that folder

## 3.9.0 (2026-05-19)

### Features

- `sync` also syncs the parents of a pack
- Added `sync-this-only` to sync a pack without its parents
- Faster patching

## 3.8.1 (2026-05-14)

### Fixes

- Fixed launching on Linux

## 3.8.0 (2026-05-06)

### Features

- Faster reading and writing of files
- Quick check for whether a pack is up to date

## 3.7.2 (2026-04-17)

### Fixes

- Fixed enabled optionals of parent packs not being loaded

## 3.7.1 (2026-04-12)

### Fixes

- Fixed packs failing to update

## 3.6.0 (2026-04-03)

### Fixes

- Optionals are inherited from parent packs again

## 3.5.0 (2026-03-29)

### Features

- Added deb and rpm packages

## 3.4.0 (2026-03-15)

### Features

- Added external addons, managed with `externals add` and `externals toggle`
- Added `optionals toggle`
- Sync shows the total size change

## 3.3.0 (2026-03-07)

### Features

- Set a sensible default log level

### Fixes

- `--version` reports the released version

## 3.2.1 (2026-02-22)

### Features

- Added `--log-level`

### Fixes

- Fixed a patching issue

## 3.1.9 (2026-02-21)

### Features

- Faster diffing

### Fixes

- Fixed wrong ranges being used when patching
- Fixed the wrong download size being shown for PBOs
- Fixed indexing issues

## 3.0.0 (2025-12-31)

### Breaking Changes

- Changed how addons are stored in the pack config

### Features

- Addons can be optional

### Fixes

- Fixed launching packs that have addons with spaces in their names

## 2.0.0 (2025-12-31)

### Breaking Changes

- Replaced the pack manifest with indexes and renamed the local config files

### Features

- Progress bars for indexing and syncing
- `--silent` option for `sync` and `update`
- Sizes are shown in a readable format

### Fixes

- Fixed launching
- Fixed wrong checksums and sizes for PBOs
- Fixed initialization of packs

## 1.1.0 (2025-12-19)

### Features

- `sync` also syncs the repo config, so added and removed packs are picked up

## 1.0.0 (2025-12-14)

### Features

- Added `add-pack`, a repo can have multiple packs
- Parallel indexing and syncing, with progress output

### Fixes

- Fixed launching

## 0.0.5 (2025-12-02)

### Breaking Changes

- Reworked the manifest file
- The remote URL of `init-remote` is now a positional argument

### Features

- Clearer error messages

## 0.0.4 (2025-11-29)

### Fixes

- `sync` saves the updated manifest

## 0.0.2 (2025-11-29)

### Features

- Added the `launch` command

## 0.0.1 (2025-11-29)

Initial alpha release.
