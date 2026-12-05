# Routes

The library has the version route, the health route, and the SPA route.

- The SPA route gives 404 for a missing path whose last segment contains a dot, because that path is a file and not a page. Thus a page path cannot have a dot in its last segment.
