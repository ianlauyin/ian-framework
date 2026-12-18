# State modules

`StateModule` is a base class that holds a store and has the hook `onRegister`. `registerStateModule` adds a module to `StateModuleRegistry`.

- Only a class that extends `StateModule` can write to the store. `state` is public, so `readModuleState` and a different module can read the store.
- The app adds each module to `StateModuleRegistry` with declaration merging on the package `ian-framework-frontend`.
- `readModuleState` gives only the store of a module by its name, so a page and a component read the store directly, and a component cannot call an action of the module. It reads the map each time, and it throws when the module is not registered.
- `module/index.ts` registers each module and does not export the instance, so only a page or a module gets a module, through `this.modules`. A module that `module/index.ts` does not import is not registered. `moduleMap` is not exported from the package.
- `modules` is protected and reads the map each time, so a module can read a module that is registered after it.
- The extended class gives its own name as the second type parameter. `modules` does not have that name, so a module cannot call itself through `modules`. `registerStateModule` does not take a module that has a different name.
- `registerStateModule` calls `onRegister` at once and does not wait for it. `onRegister` is public, so `registerStateModule` can call it without a cast.
- A name that is registered again throws. The duplicate check reads only own properties, so a module name can be an object prototype property.
