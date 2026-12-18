# Page hooks

- `providePageContext` calls `onEnter` after the first settle and calls `onLeave` when the page is disposed.
- `onEnter` gets the route params. Outside a router, the params are an empty object.
- When a route param changes, `providePageContext` calls `onLeave`, then `onEnter` with the new params, and starts the tick timer again. Thus a page that stays mounted for a different param value starts as a new visit. A change of the query string does not do this.
- The params are those of the full matched path, because the router does not give the params of one route level. Thus a layout page also enters again when a param of a child route changes.
- `providePageContext` calls `onTick` each `tickIntervalMs` milliseconds, only when the extended class overrides `onTick`, so a page without `onTick` has no timer.
- The default `tickIntervalMs` is 60,000, because each tick records a log event and the log queue holds a maximum of 1,000 events. `providePageContext` reads `tickIntervalMs` after the constructor, so an extended class can set it in its constructor or as a field.
- A hook returns `void` or `Promise<void>`, so a hook with no `await` does not return `Promise.resolve()`.
- A hook does not wait for the previous hook, so a slow `onTick` can run at the same time as the next `onTick`.
- Each hook call goes through `BrowserLogger.logOperation` with the action `{logName}.{hook}`, so the log has the latency and the error of the hook. The extended class sets `logName`, because a minified build changes the class name.
- The page does not catch the error after `BrowserLogger.logOperation` records it, so the exception handler of the project gets each hook error. The cost is a second log event, `WINDOW/unhandledrejection`, for each failed hook.
