# TypeScript rules of `ian-lint`

`no-comment` is in `no-comment.md`.

## Folders and import paths

- An ajax file is a file below `util/ajax` in the src folder. `ajax-backend-sync` checks its name and its contents (`project_structure.md`).
- The module folder is `module` directly in the src folder.
- The page folder is `page` directly in the src folder, and it is the root page.

These decisions apply to `import-boundary` and `unrelated-page-import`:

- An alias path and a relative path are each checked. A relative path that goes out of the src folder is not checked.
- An `import`, a re-export with `from`, and an `import()` with a string literal are each checked.

## `ajax-folder`

- It checks each TypeScript file below `src/util/ajax`. The folder has the full contract with the backend, and it depends on no other code of the project. `ajax-backend-sync`, `error-message-sync`, `shared-type-sync`, and `view-sync` compare only the files of this folder. Thus a backend type in a different place is not compared.
- The folder has only `error-message.ts`, `shared-type.ts`, and the folders `api` and `view`. A different file is an error at line 1.
- An import has a target in `util/ajax`, or it is an import from `ian-framework-fe`. Each other import is an error, also a type import, a re-export with `from`, an `import()`, and an import from a different package. An alias path and a relative path are each checked.
- Trade-off: a function that uses an error message and also the type of the dictionary, such as one that gives the key of a text, cannot be in `error-message.ts`. Put it in a different file of `util`.

## `ajax-import`

- Only `module/{module}/index.ts` can import a value from a file below `util/ajax/api`. Each other file can import only a type: `import type {A}`, or `import {type A, type B}`. An import with `type` only on some names is a value import.
- An `import`, a re-export with `from`, and an `import()` are each checked. An alias path and a relative path are each checked. A test file is not checked.

## `component-props`

- It checks each `.tsx` file below `src/component`. A component is an exported function declaration with the return type `JSX.Element`. `no-assigned-function` and `component-signature` make each component have this form, so the rule does not check a `const` component or a component with no return type. The rule checks each component of the file, and the name of the file has no effect.
- The props type is the type of the first parameter. A first parameter with a type has the type `Props`, also with type arguments. An inline type, a qualified name, and each other type are errors. A first parameter with no type and a component with no parameter are not checked.
- The file of the component declares `Props`, as an exported interface before the first component that uses it. An imported `Props` is an error. The rule checks the declaration one time, also when more than one component uses `Props`.
- The props type of a component of a page is not checked.

## `file-name`

The rule is the same as `file-name` of the framework linter (`../framework_fe/ts.md`), with these exceptions:

- The rule does not check an `index` file, thus no rule compares the export of an `index.tsx` with the name of its folder or its page.
- The rule does not check a file below `util/ajax`, because `ajax-backend-sync` gives its name (`project_structure.md`).
- A file with an exported function that has the return type `JSX.Element` is a component file. The folder and the extension of the file have no effect. A component file has an exported component with the name of the file, and it can have other exports. It cannot have a name in `kebab-case`, also when it exports more than one component. For a component file, the check of the framework linter does not run.

## `framework-import`

- It tells which folder can import a name of `ian-framework-fe`. A value import of `ajax` or `upload` is an error in each file that is not below `util/ajax/api`. A value import of `moduleState` is an error in each file in `component`. A type import, an import of a different name, and a test file are not errors. A re-export and a namespace import are not checked.

## `import-boundary`

- A file in `component` does not import from `page` or `module`. A file in `util` or `i18n` does not import from `component`, `page`, or `module`. A file in `module` does not import from `component` or `page`.
- Each other file does not import from `module`.
- A type import is correct in each folder, because the compiled code does not contain it. `import type`, `import {type A, type B}`, `export type`, and `export type *` are type imports. An import with `type` only on some names is a value import.
- A file in `module/{module}` can import a file in the same module, and not a file in a different module.
- `module/index.ts` can import each module, because it registers them. `index.tsx` directly in the src folder can import the `module` folder itself, such as `./module`, because this import runs `module/index.ts`. An import of one module there is an error.
- A test file is not checked. A file outside the src folder is checked.

## `jsx-prop-read`

- It checks each `.tsx` file in `src`. In Solid, a JSX prop is a getter, and each read makes its elements again. A JSX prop is a member with the type `JSX.Element` in the type of the first parameter of a top-level function: an inline type, or an interface of the same file. When a condition (`when` of `<Show>` or `<Match>`, `a ? b : c`, `a && b`) reads a JSX prop and its body reads it again, the rule reports the second read. A read from `rest` of `const rest = omit(props, ...)` is also a read of the prop.

## `module-definition`

- It checks `module/{module}/index.ts`. The names come from the folder name. A `-` and a `_` each start a new word.
- Apart from the imports, only the exported class `{Module}Module` is allowed. An interface or a type alias at the top level is an error, also when it is exported.
- The class extends `Module` by a plain name. The file imports `Module` from `ian-framework-fe` with no alias. The method `initialStore` is not checked, because it is abstract in `Module` and TypeScript makes it necessary.

## `module-registration`

- It checks `module/index.ts`. The framework import is only `registerModule` from `ian-framework-fe` with no alias. Each other import is one module class from `./{module}`, with no alias.
- The file has `declare module "ian-framework-fe"` with only `interface ModuleMap`. Apart from the imports and that declaration, only `registerModule` calls are allowed. Each module class import has the call `registerModule("{module}", new {Module}Module())`. The key is the folder name in camel case.

## `no-direct-browser-io`

- `fetch`, `XMLHttpRequest`, `localStorage`, and `sessionStorage` are errors when the file does not declare the name, also as a property of `window`, `globalThis`, or `self`. The fix is a function in `util/ajax/api` that calls `ajax` or `upload`, or `downloadFile` or `createStorage` of `ian-framework-fe`.
- A name of a type, a name that the file declares or imports, a property of a different object, and a test file are not errors.

## `page-action-read`

- Only a `.tsx` file in `page` is checked.
- A page object is a plain name that ends with `Page`. A read of `action` on a page object is permitted only as the full value of a `const` that is a direct statement of the body of a top-level function declaration. The function can have an export or a default export.
- A read in a nested function, in a block, in a `let`, or at the top level of the file is an error. A read of a different property, such as `state`, `data`, or `loading`, is not checked.

## `page-context`

- It checks the `context.ts` of each page, and `context.ts` directly in `page`, which is the context of the root page. A `context.ts` in a folder that is not a page is not checked. A page with no `context.ts` is not an error.
- The names come from the folder of the page. The name of the root page is `main`. The class has the name `{Page}Page`. The property `name` and the method `initialState` are not checked, because they are abstract in `PageContext` and TypeScript makes them necessary. The file exports the constant `{page}Page` with the value `registerPage(new {Page}Page())`. The file can import `registerPage` with an alias, because the page `register` has an export with that name.
- The file imports `PageContext` from `ian-framework-fe` with no alias and has a class that extends `PageContext` by a plain name. The class has no `export`, because other files use the page only through the constant `{page}Page`.
- The file has only the imports, the page class, and its registration. Each other top-level statement is an error. Move the code to a field of the class, or to `util` next to `context.ts`. Move a type to `type.ts`. `initialState` runs before the instance fields have a value, so a value that it reads must be a `static` field or be in `util`. When the file has no page class, only that error shows.

## `page-main-folder`

- It checks each `.tsx` file in `src/page`. The file is in the `Main` folder of its page, at any depth, or it is `Main.tsx` directly in the page folder. A `.tsx` file directly in the page folder, in a different component folder of the page, or in its `util` is an error.
- `Main.tsx` is correct because `no-lone-index` does not permit a `Main` folder with only `index.tsx` (`fe_structure.md`).
- A `.ts` file, such as `context.ts`, `type.ts`, or a file in `util`, is not checked.

## `relative-import`

- A relative path into `component`, `util`, `module`, or `page` of the src folder, or to `i18n` itself, is an error. The import must use the alias: `component/...`, `util/...`, `module/...`, `page/...`, or `i18n`. A type import is also an error.
- A path to a file in the folder of the importing file, or below it, is not an error. Thus `./type` in `module/{module}/index.ts` is correct.
- `../` from one file in `util` to a different file in `util` is an error. This is the same for `component`, `module`, and `page`. Thus a file in `page/login/Main` imports `page/login/context`, and not `../context`, and a component imports `component/Icon`, and not `../Icon`.
- A relative path to the `component`, `util`, `module`, or `page` folder itself, such as `./module` in `src/index.tsx`, is not an error, because it has no alias.
- A relative path to a file in `i18n`, such as `../../i18n/type`, is not an error, because `i18n/*` is not an alias.
- A relative path to a target with no alias goes up a maximum of two folders: `../../style/a` is correct, and `../../../style/a` is an error. This is also checked in a test file and for a path that goes out of the src folder. The Biome configuration does not check this.
- Only a folder directly in the src folder counts as an alias folder: `./util/a` in a component is not an error. In a test file, a path to an alias folder is not an error.
- The rule checks the form of the path. `import-boundary`, `unrelated-page-import`, and `ajax-import` check if the file can import the target. They stay separate, because each one has a different reason, a different fix, and different exceptions for type imports and test files.

## `solid-import`

- An import of `createContext` or `createStore` from `solid-js` is an error in each file in `src`, also with an alias. A component gets its values through props and has its own state in `createSignal`. `PageContext` and `Module` of `ian-framework-fe` have the state of a page and of a module. A test file is not checked. A namespace import is not checked.

## `top-level-name-case`

The rule is the same as `top-level-name-case` of the framework linter (`../framework_fe/ts.md`), with these exceptions:

- The result of `lazy`, and a `.Provider` member, is `PascalCase`. The result of `registerPage` is not checked, because `page-context` checks its name. The rule finds these two functions only by their import from `solid-js` or `ian-framework-fe`, also with an alias. A name that starts with `use` is `camelCase`. The framework has no such constant.
- Constants in `src/i18n` are not checked.
- There is no decorator kind.

## `unrelated-page-import`

- A page is a folder below `page` with a name that starts with an ASCII lowercase letter and is not `util`, with only pages between it and `page`. A folder with a different name, such as `Main` or `util`, is a part of its page and is not a page.
- A file in a page can import a file in its own page, in a parent page, or in a child page. All other pages are unrelated pages, and an import from them is an error.
- It is a `ts` rule, so it does not know if the last part of an import path is a file or a folder. It reads the last part as a file name. Trade-off: an import of an unrelated page folder itself, such as `page/order`, is not an error. An import of `page/order/type` or `page/order/Main` is an error.
- A file of the root page, such as `page/Main/Router.tsx`, and a file outside `page` are not checked. `import type` is checked, because a type also ties two pages.
