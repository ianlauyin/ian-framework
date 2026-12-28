# Page loading

`AsyncContent` is the suspense boundary for the page outlet.

- An app loads a page with `lazy` of `solid-js` and its `export` option, because a page file exports a named component: `lazy(() => import("./login/Main"), {export: "Login"})`. The framework has no helper for this.
- An app can also use `AsyncContent` in a nested layout route when only that outlet is dim.
- The first load shows `loadingOverlay`. A later navigation keeps the current page.
- While a navigation is in progress, the outlet has opacity 0.5, blocks pointer events, shows `loadingOverlay` over it, and has `aria-busy` set to the text `true`, because a boolean `true` becomes an empty attribute. The chrome outside `AsyncContent` keeps full opacity.
- The two outlet wrappers have the full height of the parent, so a page can use `min-height: 100%`.
- `loadingOverlay` is required and comes from the caller, because the framework has no loading view and no locale text.
