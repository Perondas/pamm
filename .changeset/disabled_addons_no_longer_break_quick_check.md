---
ui: patch
lib: patch
cli: patch
---

# Disabled addons no longer break quick check

Fixed a bug where having any addon disabled would cause the quick check to fail, even if all enabled addons were up to
date.