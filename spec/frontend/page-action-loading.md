# Page action loading

- `loading` reads a private counter signal that is separate from `state`, so the page store has no loading field.
- `withLoading` adds 1 to the counter before the work and removes 1 after the work ends or fails. It gives the result or the error of the work.
- `loading` is `true` while the counter is more than 0, so it stays `true` until the last of the overlapping works ends.
- `createPageBinding` reads `loading` each time the caller reads it. `actions` does not give `loading`.
- A page has one loading flag. A page that needs a flag for each item uses its own store field.
