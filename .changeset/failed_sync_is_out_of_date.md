---
cli: patch
ui: patch
lib: patch
---

# Failed syncs are reported as out of date

The expected checksums are now stored after a sync has been applied instead of before, so a pack whose download failed is
no longer reported as up to date.
