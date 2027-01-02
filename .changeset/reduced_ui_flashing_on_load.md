---
ui: patch
---

# Reduced UI flashing on load

Reduced the flashing of the UI when loading a repo by only updating the state if it has changed. This avoids unnecessary
rebuilds and reduces the UI flashing on load.