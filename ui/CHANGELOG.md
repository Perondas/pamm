# Changelog

Up to 6.1.3 the cli and ui were released together under a single `v<version>` tag. The ui was added in 3.1.9. Versions
that changed nothing for the ui are left out.

## 6.4.0 (2027-01-02)

### Features

#### Subscribe to missing workshop addons

pamm can now subscribe to the workshop addons of a pack that were not found, instead of only linking to them. In the UI
there is a "Subscribe to all" button below the list of missing addons, the cli asks after a sync. Steam has to be
running, and downloads the addons afterwards.

The Steam API library is now shipped along with pamm. When using the cli from the `.tar.gz` or `.zip` archive, keep it in
the same folder as `pamm_cli`.

### Fixes

#### Fixed null error

Fixed a null error that occurred when trying to display the CDLC of a pack before it was fully loaded.

#### Fixed repo name not showing on initial load

Fixed an issue where when starting pamm ui, the repo name would show the path instead of the actual repo name.

#### Reduced UI flashing on load

Reduced the flashing of the UI when loading a repo by only updating the state if it has changed. This avoids unnecessary
rebuilds and reduces the UI flashing on load.

## 6.3.0 (2026-12-28)

### Features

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

#### Quick check after downloading

The status of a pack is now checked again when the download screen is closed, instead of when the download starts.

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

#### Updated update check to work with new release system

The UI now checks only the UI tag when looking for new releases.

### Fixes

#### Lowered MAX_RANGES_PER_REQUEST

This should fix pipe errors when downloading PBOs with lots of changes

## 6.1.3 (2026-12-14)

### Fixes

- Fixed the display of negative sizes on the sync screen

## 6.1.2 (2026-12-14)

### Fixes

- Fixed network errors when syncing files with a large number of changes

## 6.1.1 (2026-12-09)

### Fixes

- Fixed an error on startup when the last selected repo is no longer in the list

## 6.1.0 (2026-12-09)

### Features

- The last selected repo is remembered

## 6.0.2 (2026-12-02)

### Fixes

- Fixed patched PBOs missing a padding byte

## 6.0.1 (2026-12-01)

### Fixes

- Fixed PBO checksums being read from the wrong position when indexing

## 6.0.0 (2026-11-28)

### Breaking Changes

- Repo layout version 4. Repos from 5.x are migrated automatically and can't be opened by older versions afterwards.
  Repos last opened with a version before 5.0.0 can no longer be migrated, open them with 5.x first

### Features

- Redesigned the main, sync and download screens
- Packs can have multiple parents
- Clearer error messages and better logging

## 5.2.0 (2026-11-22)

### Features

- Packs can include Steam workshop addons, missing ones are shown when syncing
- CDLC compatibility mods are loaded automatically when the player doesn't own the CDLC
- The content of a pack can be deleted from disk

## 5.1.0 (2026-10-28)

### Features

- Packs can require a CDLC, which is loaded on launch
- Added more information to the pack details

## 5.0.0 (2026-10-23)

### Breaking Changes

- Repo layout version 3. Repos are migrated automatically and can't be opened by older versions afterwards

## 4.8.0 (2026-10-17)

### Features

- Steam workshop addons show up in the external addons automatically

## 4.7.0 (2026-10-11)

### Features

- Downloads can be cancelled
- Faster indexing and syncing through async IO

## 4.6.0 (2026-10-11)

### Features

- Launching on Linux through Steam and Proton, with native and Flatpak Steam and any Steam library
- Added a Steam setup button, which shows what has to be configured for a repo on Linux
- Added a Proton menu, which can install and launch TeamSpeak, open a file browser in the Proton prefix, and stop
  everything running in it

## 4.5.2 (2026-09-28)

### Fixes

- Fixed the wrong download size being shown

## 4.5.1 (2026-09-13)

### Features

- The folder of a repo can be opened from the ui
- Improved the dialog for adding local packs

## 4.5.0 (2026-09-11)

### Features

- Mission maker mode: create and remove local packs
- Packs can be launched without optionals
- Removed the autostart option from the Windows installer

## 4.4.0 (2026-08-15)

### Features

- The remote URL of a repo can be edited

### Fixes

- Fixed a conflict when only the upper and lower case of a folder name changed

## 4.3.0 (2026-08-07)

### Features

- Arma can be started directly instead of through Steam (Windows only)
- Logs and the version can be selected and copied

## 4.2.0 (2026-07-29)

### Features

- Repos can be moved to another folder
- CDLCs can be added to the launch parameters from a list
- External addons can be deleted
- The path of a repo can be selected and copied

## 4.1.0 (2026-07-26)

### Features

- Repos can have their own color, icon and banner, and packs their own icon
- Added a settings page with light and dark theme and a custom color

### Fixes

- Fixed pack configs being downloaded from the wrong URL

## 4.0.0 (2026-07-10)

### Breaking Changes

- New repo layout (version 2) with one folder per pack. Repos are migrated automatically

## 3.9.2 (2026-06-25)

### Features

- Downloads show speed and remaining time
- Smoother download progress

## 3.9.1 (2026-06-09)

### Features

- The launch parameters set by the repo are shown next to your own

### Fixes

- Fixed issues on the sync screen

## 3.9.0 (2026-05-19)

### Features

- Syncing a pack also syncs its parents
- Faster patching

## 3.8.1 (2026-05-14)

### Fixes

- Fixed launching on Linux

## 3.8.0 (2026-05-06)

### Features

- Packs show whether an update is available
- Faster reading and writing of files

## 3.7.2 (2026-04-17)

### Fixes

- Fixed enabled optionals of parent packs not being loaded

## 3.7.1 (2026-04-12)

### Fixes

- Fixed packs failing to update

## 3.7.0 (2026-04-12)

### Features

- Added a dialog for when a new version of pamm is available

## 3.6.0 (2026-04-03)

### Features

- Launch parameters can be edited

### Fixes

- Optionals are inherited from parent packs again

## 3.5.1 (2026-03-29)

### Features

- Errors when launching are shown

## 3.5.0 (2026-03-29)

### Features

- Added a Windows installer and deb and rpm packages
- Added a log view, which also shows the version
- New logo, colors and icons

## 3.4.0 (2026-03-15)

### Features

- Added management of external addons
- The sync screen shows the total size change

## 3.3.0 (2026-03-07)

### Features

- Improved the sync and download screens

### Fixes

- Syncing no longer clears the cache

## 3.2.1 (2026-02-22)

### Fixes

- Fixed a patching issue

## 3.2.0 (2026-02-21)

### Features

- Errors are shown when syncing and downloading, and the download screen can be left after one
- Addons in the pack details are sorted

## 3.1.9 (2026-02-21)

First release of the ui: add and edit repos, sync and launch packs, toggle optionals, and repair broken repos.
