---
ui: minor
cli: minor
lib: major
---

# Support multiple enabled CDLC

Packs can now enable more than one CDLC at one time. This should load all compatible CDLCs when launching the pack. This
is a breaking change as it changes the file contents of `pack.config.json` and therefore migrates from file layout 4
to 5. While this is backwards compatible, the migration is irreversible.
