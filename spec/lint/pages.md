# Pages

Only the `project` ruleset runs these rules. The page folder is `page` directly in the src folder, and it is the root page.

- `page-context`: It checks the `context.ts` of each page, and `context.ts` directly in `page`, which is the context of the root page. A `context.ts` in a folder that is not a page is not checked. A page with no `context.ts` is not an error.
- `page-context`: The names come from the folder of the page. The name of the root page is `main`. The class has the name `{Page}Page`. The class has a property `name` with the page name in camel case as a string literal. The file exports the constant `{page}Page` with the value `registerPage(new {Page}Page())`. The file can import `registerPage` with an alias, because the page `register` has an export with that name.
- `page-context`: The file imports `PageContext` from `ian-framework-fe` with no alias and has an exported class that extends `PageContext` by a plain name. The file has the constant `initialState`, and its type is a name that the file imports from `./type`.
- `page-context`: A class that extends `PageContext<object>` has no store, and that file does not need `initialState`. When that file has `initialState`, its type is checked.
- `page-import`: A page is a folder below `page` with a name that starts with a lowercase letter, with only pages between it and `page`. A folder with a different name, such as `Main`, is a part of its page and is not a page.
- `page-import`: A file in a page can import a file in its own page, in a parent page, or in a child page. A path into a different branch of pages is an error.
- `page-import`: When the path ends at the first page name that differs, a folder with that name is a sibling page and a file is a file of a parent page. The file tree gives the answer, so a folder with no checked file below it is not a page.
- `page-import`: It is a folder rule, because it needs the file tree. It reads the parsed page files of the file tree. An ignore comment stops it.
- `page-import`: A file of the root page, such as `page/Main/Router.tsx`, and a file outside `page` are not checked. `import type` is checked, because a type also ties two pages.
- `capture-action-name`: It checks the action name of `Logger.capture` in a class that extends `PageContext` by a plain name. The page name is the class name without the `Page` at the end, with a lowercase first letter. The folder of the file does not give the page name. The method is the class method that contains the call.
- `capture-action-name`: A first argument that is not a string literal is an error. A call outside a method of such a class is not checked.
- `no-arrow-method`: A class property that is an arrow function is an error in a class that extends `PageContext` or `Module` by a plain name. A function expression is not an error.
- `page-action-first`: A page object is a plain name that ends with `Page`. A read of `action` on a page object is permitted only as the full value of a `const` that is a direct statement of the body of a top-level function declaration. The function can have an export or a default export.
- `page-action-first`: A read in a nested function, in a block, in a `let`, or at the top level of the file is an error. A read of a different property, such as `state`, `data`, or `loading`, is not checked.
