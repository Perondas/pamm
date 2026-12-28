---
cli: minor
ui: minor
lib: major
---

# User settings can be ignored selectively

Launching can now ignore only the enabled optionals, the externals or the disabled addons, instead of always all of
them. In the cli use the `--ignore-optionals`, `--ignore-externals` and `--ignore-disabled-addons` flags.
In the UI there is a checkbox for each when the mission maker mode is enabled. Ignoring everything at once still works as
before.
