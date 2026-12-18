# Route loading boundary

`lazyComponent` is the lazy page helper. `RouteLoadingBoundary` is the suspense boundary for the page outlet.

- `lazyComponent` gives Solid `lazy` a module whose `default` is the loaded component, because Solid `lazy` reads `default` and a page file exports a named component.
- An app can also use `RouteLoadingBoundary` in a nested layout route when only that outlet is dim.
- The first load shows `loadingOverlay`. A later navigation keeps the current page.
- While a navigation is in progress, the outlet has opacity 0.5, blocks pointer events, shows `loadingOverlay` over it, and has `aria-busy` set to the text `true`, because a boolean `true` becomes an empty attribute. The chrome outside `RouteLoadingBoundary` keeps full opacity.
- The two outlet wrappers have the full height of the parent, so a page can use `min-height: 100%`.
- `loadingOverlay` is required and comes from the caller, because the framework has no loading view and no locale text.
