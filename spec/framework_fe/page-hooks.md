# Page hooks

- `provide` calls `onEnter` after the first settle and calls `onLeave` when the page is disposed.
- `provide` calls `onTick` each `tickInterval` milliseconds, only when the extended class overrides `onTick`, so a page without `onTick` has no timer.
- The default `tickInterval` is 60,000, because each tick records a log event and the log queue holds a maximum of 1,000 events. `provide` reads `tickInterval` after the constructor, so an extended class can set it in its constructor or as a field.
- A hook returns `void` or `Promise<void>`, so a hook with no `await` does not return `Promise.resolve()`.
- A hook does not wait for the previous hook, so a slow `onTick` can run at the same time as the next `onTick`.
- Each hook call goes through `Logger.capture` with the action `{name}.{hook}`, so the log has the latency and the error of the hook. The extended class sets `name`, because a minified build changes the class name.
- The page does not catch the error after `Logger.capture` records it, so the exception handler of the project gets each hook error. The cost is a second log event, `WINDOW/unhandledrejection`, for each failed hook.
