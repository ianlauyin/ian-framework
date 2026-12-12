# Page context

`PageContext` is a base class that holds a store and gives its instance to its children through a context. `registerPage` gives `action` and `state` to the children.

- `PageContext` does not extend `Module`.
- Only a class that extends `PageContext` can write to the store. A child reads the store through the `state` of `registerPage`.
- Each page instance has its own context, so no page shares a context with a different page.
- `provide` gets the children as a function, because a child that is made before the call is outside the context. `provide` is an arrow function, so a caller can use it without the instance.
- `action` gives only the public methods of the extended class that return `void` or `Promise<void>`, so an action gives no output and a child reads each value through `state`. It throws when the reader is not in the children of that page. `registerPage` reads `action` each time the caller reads it, because `action` reads the context of the caller.
- The `state` of `registerPage` gives the store fields and the public members that are not methods, so a child reads a store field or a getter through `state` and calls a method through `action`. In the extended class, `this.state` is only the store. When a store field and a getter have the same name, `state` gives the store field. The type splits a getter from a method by the type of the value, because TypeScript cannot see a getter in a type. `state` does not read the context, so a reader outside the page can read it.
- `modules` is protected, so only the extended class reads the modules, and `action` does not give them. The type of `modules` gives only the methods of each module that return `void` or `Promise<void>`, and not `onInit`, so a page calls an action through `modules` and reads the store with `moduleState`. The limit is only in the types. `modules` reads the map each time, so a page that is made before a module is registered gets that module. A page that reads a module that is not registered throws.
- `@Log` is a decorator for an action that returns `void` or `Promise<void>`. It sends the action through `Logger.capture` with the action name `{name}/{method}`. A sync action runs immediately. A sync action that throws does not throw to its caller: the error goes to the log and to an unhandled rejection.
- `@Loading` is a decorator for an action that returns `Promise<void>`. It sends the action through `withLoading`. The top decorator is the outer one, so `@Log` above `@Loading` also records the latency of the full action.
- The decorators are legacy decorators, because Vite does not transform standard decorators. A project that uses them sets `experimentalDecorators` in its `tsconfig.json`.
