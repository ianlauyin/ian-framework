# State module rules

The module folder is `module` directly in the src folder.

- `state-module-folder-layout` (cross-file rule): When the `module` folder exists, it must have `index.ts`. Each module folder has an `index.ts` and a `types.ts`. A TypeScript file directly in `module`, other than `index.ts`, is an error. A folder deeper in a module folder is not checked.
- `state-module-class-shape` (TypeScript rule): It checks `module/{module}/index.ts`. The names come from the folder name. A `-` and a `_` each start a new word.
- `state-module-class-shape`: Apart from the imports, only the constant `initialStore` and the exported class `{Name}Module` are allowed. An interface or a type alias at the top level is an error, also when it is exported.
- `state-module-class-shape`: The class extends `StateModule` by a plain name. The file imports `StateModule` from `ian-framework-frontend` with no alias. The type of `initialStore` is a name that the file imports from `./types`. An alias on that import is not an error.
- `state-module-registration-file`: It checks `module/index.ts`. The framework import is only `registerStateModule` from `ian-framework-frontend` with no alias. Each other import is one module class from `./{module}` or `module/{module}`, with no alias.
- `state-module-registration-file`: The file has `declare module "ian-framework-frontend"` with only `interface StateModuleRegistry`. Apart from the imports and that declaration, only `registerStateModule` calls are allowed. Each module class import has the call `registerStateModule("{module}", new {Name}Module())`. The key is the folder name in camel case.
- `state-module-import-scope`: An alias path that starts with `module` and a relative path into `module` are each an error. A file in `module/{module}` can import a file in the same module, and not a file in a different module.
- `state-module-import-scope`: `index.tsx` directly in the src folder is not checked, because it imports `module/index.ts`. `module/index.ts` is not checked, because it imports each module one time. A nested `index.tsx` is checked.
- `state-module-import-scope`: `import type`, `export type`, and `export type *` are not errors, because a type gives no access to the module. An import with `type` only on some names is checked.
