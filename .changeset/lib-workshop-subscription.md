---
lib: major
---

# Add Workshop addon subscription support

The library now provides a new public `subscribe_to_item` API for subscribing to Steam Workshop addons by published file ID.

`PackAddon::workshop_id` exposes the numeric Steam Workshop ID for Workshop-backed addons, and client builds include the Steamworks dependency required for subscription callbacks.

This is a breaking change for consumers that use the platform APIs: the entire `platform` module is now gated behind the `client` feature. Code using `platform`, including platform-specific Steam and Proton modules, must enable `client` explicitly. Several client-only addon and pack-reading modules have also been gated behind the same feature.
