---
cli: minor
ui: minor
lib: minor
---

# Subscribe to missing workshop addons

pamm can now subscribe to the workshop addons of a pack that were not found, instead of only linking to them. In the UI
there is a "Subscribe to all" button below the list of missing addons, the cli asks after a sync. Steam has to be
running, and downloads the addons afterwards.

The Steam API library is now shipped along with pamm. When using the cli from the `.tar.gz` or `.zip` archive, keep it in
the same folder as `pamm_cli`.
