# Module

`Module` is a base class that holds a store and has the hook `onInit`. `registerModule` adds a module to `ModuleMap`.

- Only a class that extends `Module` can write to the store. `state` is public, so `moduleState` and a different module can read the store.
- The extended class gives the first store with the abstract method `initialStore`. The constructor calls it before the fields of the extended class have a value, so it must not read `this`. A reset can call it again, because each call makes a new object.
- The app adds each module to `ModuleMap` with declaration merging on the package `ian-framework-fe`.
- `moduleState` gives only the store of a module by its name, so a page and a component read the store directly, and a component cannot call an action of the module. It reads the map each time, and it throws when the module is not registered.
- `module/index.ts` registers each module and does not export the instance, so only a page or a module gets a module, through `this.appModules`. A module that `module/index.ts` does not import is not registered. `moduleMap` is not exported from the package.
- `appModules` is protected and reads the map each time, so a module can read a module that is registered after it.
- The extended class gives its own name as the second type parameter. `appModules` does not have that name, so a module cannot call itself through `appModules`. `registerModule` does not take a module that has a different name.
- `registerModule` calls `onInit` at once and does not wait for it. `onInit` is public, so `registerModule` can call it without a cast.
- A name that is registered again throws. The duplicate check reads only own properties, so a module name can be an object prototype property.
