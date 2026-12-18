# Route group router

`RouteGroupRouter` is the router for keyed route groups. A list of active keys selects the groups.

- The router has the routes of each group whose key is in `activeKeys`, in the order of `routeGroups`.
- A path that no route of an active group matches goes to `fallbackPath` and replaces the history entry. When `fallbackPath` also has no route of an active group, the router renders nothing.
- A change of the active groups makes a new router.
- All active routes are below one root `RouteLoadingBoundary`, so the loading boundary stays the same across route groups.
