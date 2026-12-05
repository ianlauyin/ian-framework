# Modules

Only the `project` ruleset runs these rules. The module folder is `module` directly in the src folder.

- `module-shape` (folder rule): When the `module` folder exists, it must have `index.ts`. Each module folder has an `index.ts` and a `type.ts`. A TypeScript file directly in `module`, other than `index.ts`, is an error. A folder deeper in a module folder is not checked.
- `module-shape` (TypeScript rule): It checks `module/{module}/index.ts`. The names come from the folder name. A `-` and a `_` each start a new word.
- `module-shape`: Apart from the imports, only the constant `initialStore` and the exported class `{Module}Module` are allowed. An interface or a type alias at the top level is an error, also when it is exported.
- `module-shape`: The class extends `Module` by a plain name. The file imports `Module` from `ian-framework-fe` with no alias. The type of `initialStore` is a name that the file imports from `./type`. An alias on that import is not an error.
- `module-registration`: It checks `module/index.ts`. The framework import is only `registerModule` from `ian-framework-fe` with no alias. Each other import is one module class from `./{module}` or `module/{module}`, with no alias.
- `module-registration`: The file has `declare module "ian-framework-fe"` with only `interface ModuleMap`. Apart from the imports and that declaration, only `registerModule` calls are allowed. Each module class import has the call `registerModule("{module}", new {Module}Module())`. The key is the folder name in camel case.
- `module-import`: An alias path that starts with `module` and a relative path into `module` are each an error. A file in `module/{module}` can import a file in the same module, and not a file in a different module.
- `module-import`: `index.tsx` directly in the src folder is not checked, because it imports `module/index.ts`. `module/index.ts` is not checked, because it imports each module one time. A nested `index.tsx` is checked.
- `module-import`: `import type`, `export type`, and `export type *` are not errors, because a type gives no access to the module. An import with `type` only on some names is checked.
