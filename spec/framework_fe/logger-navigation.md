# Logger: navigation

- `trackNavigation` wraps `history.pushState` and `history.replaceState`, because the browser sends no event for those calls. It does not use a router.
- It stores the page URL in the context `requestUrl` and records no event.
- In that URL, a parameter whose key matches a mask pattern keeps the key and has a masked value.
