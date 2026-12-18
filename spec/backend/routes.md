# Routes

The library has the version route, the health route, and the SPA route.

- The SPA route sends `Cache-Control: public, max-age=31536000, immutable` for a file in `assets/`, because Vite puts a content hash in each file name there. Thus a file in `assets/` whose name has no hash stays in the browser for one year.
- The SPA route sends `Cache-Control: no-cache` for the page and for each other file, so the browser gets the new page after a deploy.
- The SPA route gives 404 for a missing path whose last segment contains a dot, because that path is a file and not a page. Thus a page path cannot have a dot in its last segment.
