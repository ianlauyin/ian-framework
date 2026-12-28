# Frontend structure rules of `ian-lint`

## `log-usage`

- A `Logger.init` call in a file of `src` that is not `src/index.tsx` is an error. The rule reports only the first one, because a second call throws, and then it does not do the other checks. A call in a function of `src/index.tsx` is correct. A project with no `Logger.init` call is correct, because its backend can have no log route. A call of `Logger.capture` in a `context.ts` in `src/page`, at any depth, is an error: the action uses the `@Log` decorator, which makes the action name from the page and the method. This check does not need `maskPatterns`. The log masks a value only by its key in an object, so a secret parameter of a `@Log` method goes to the log as plain text. The secrets are the RegExp literals of `maskPatterns` in `src/index.tsx`: an array, or the name of a top-level `const` with an array. The rule checks the parameters only in each `context.ts` in `src/page`, because `@Log` is only for a `PageContext` class. A plain parameter of a `@Log` method with a name that one of the patterns matches is an error. A destructured parameter is not checked. In a project with no `maskPatterns`, the parameters are not checked. Trade-off: the Rust `regex` crate reads the patterns, and a pattern that it cannot read, such as one with a look-behind, is not used. An ignore comment does not stop the rule.

## `no-lone-index`

- It checks each `index.tsx` in `src`. An `index.tsx` that is the only file in its folder, with no file in a folder below it, is an error: the component is `XXX.tsx`. The other file can be of each type, such as `index.css` or a part of the component. The rule does not check a folder with a name that does not start with an uppercase letter, because `file-name` does not permit `page/about.tsx` for the page `About`.

## `no-undeclared-custom-property`

- It checks each CSS file. A `var(--name)` with a name that no CSS file of the package declares is an error, also when the `var()` has a fallback. A property that only the code sets, such as with `style` or `setProperty`, needs an `@property` or a declaration in a CSS file. The rule does not read `node_modules`, `index.html`, or the TypeScript files. An ignore comment does not stop it. Trade-off: the rule does not follow the imports and does not know the elements, so a property that a different component declares passes.

## `root-tag-sync`

`css.md` tells which selector is the root selector.

- It checks each CSS file in `src`, but not the files in `src/style`. The file has the name `index.css`, and the `index.tsx` in the same folder imports it as `./index.css`. In `src/component` and `src/page`, the root selector agrees with the root tag of the `index.tsx` in the same folder. A root selector that is not an id or a class name is not checked here, because `root-selector-name` reports it. The root tag is the first tag with a string `id` or a `class` in the JSX that the exported component returns. A tag of a component of the same file is the root tag of that component. The name of a `class` is its first class name: of a string, of a template literal, of a string `const` of the file, or of the first string of an array. A root tag with an `id` has no `class`. An ignore comment does not stop the rule.
- An `index.css` with no `index.tsx` in its folder is an error.

## `unique-page-name`

- Each page in `src/page` has its own name. The name of the root page `src/page` is `main`, and the name of each other page is the name of its folder. A `util` folder below a page is a helper folder and not a page.
- When more than one page has the same name, each duplicate page folder is an error. An ignore comment does not stop the rule.
