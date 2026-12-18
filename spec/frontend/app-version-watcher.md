# App version watcher

The checker tells the app that a new version of the app is available.

- `reload` fetches the current page, so the browser does not reuse a cached page that still names the old assets.
- Each check that gets a version that is not the version of the page calls `onVersionMismatch`, so the user gets the message again until the page reloads.
- The version request does not use the browser cache.
- A response that has no version text is ignored.
- A second `init` throws.
