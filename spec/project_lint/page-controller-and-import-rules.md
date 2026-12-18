# Page controller and import rules

The page folder is `page` directly in the src folder, and it is the root page.

- `page-controller-file-shape`: It checks the `controller.ts` of each page, and `controller.ts` directly in `page`, which is the context of the root page. A `controller.ts` in a folder that is not a page is not checked. A page with no `controller.ts` is not an error.
- `page-controller-file-shape`: The names come from the folder of the page. The name of the root page is `main`. The class has the name `{Page}Page`. The class has a property `name` with the page name in camel case as a string literal. The file exports the constant `{page}Page` with the value `createPageBinding(new {Page}Page())`. The file can import `createPageBinding` with an alias, because the page `register` has an export with that name.
- `page-controller-file-shape`: The file imports `PageController` from `ian-framework-frontend` with no alias and has an exported class that extends `PageController` by a plain name. The file has the constant `initialState`, and its type is a name that the file imports from `./types`.
- `page-controller-file-shape`: A class that extends `PageController<object>` has no store, and that file does not need `initialState`. When that file has `initialState`, its type is checked.
- `no-sibling-page-import`: A page is a folder below `page` with a name that starts with a lowercase letter, with only pages between it and `page`. A folder with a different name, such as `Main`, is a part of its page and is not a page.
- `no-sibling-page-import`: A file in a page can import a file in its own page, in a parent page, or in a child page. A path into a different branch of pages is an error.
- `no-sibling-page-import`: When the path ends at the first page name that differs, a folder with that name is a sibling page and a file is a file of a parent page. The file tree gives the answer, so a folder with no checked file below it is not a page.
- `no-sibling-page-import`: It is a folder rule, because it needs the file tree. It reads the parsed page files of the file tree. An ignore comment stops it.
- `no-sibling-page-import`: A file of the root page, such as `page/Main/Router.tsx`, and a file outside `page` are not checked. `import type` is checked, because a type also ties two pages.
- `operation-log-action-name`: It checks the action name of `BrowserLogger.logOperation` in a class that extends `PageController` by a plain name. The page name is the class name without the `Page` at the end, with a lowercase first letter. The folder of the file does not give the page name. The method is the class method that contains the call.
- `operation-log-action-name`: A first argument that is not a string literal is an error. A call outside a method of such a class is not checked.
- `no-arrow-fields-in-state-classes`: A class property that is an arrow function is an error in a class that extends `PageController` or `StateModule` by a plain name. A function expression is not an error.
- `bind-page-actions-in-component`: A page object is a plain name that ends with `Page`. A read of `actions` on a page object is permitted only as the full value of a `const` that is a direct statement of the body of a top-level function declaration. The function can have an export or a default export.
- `bind-page-actions-in-component`: A read in a nested function, in a block, in a `let`, or at the top level of the file is an error. A read of a different property, such as `state`, `data`, or `loading`, is not checked.
