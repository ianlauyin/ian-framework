# CSS rules

Stylelint checks the format of the CSS, such as the empty line before a rule.

- The root selector of a file is its first selector.
- `nested-selector` (project): It checks each CSS file. A nested selector starts with a class name, an id, a combinator (`>`, `+`, `~`), or `&`. `&:where(&)`, `& .a`, `& div`, a selector that starts with `:`, and a tag or attribute selector are errors. A top-level selector is not checked.
- `single-root-selector` (project): It checks each CSS file but `src/index.css`, which has the global styles. Each other top-level selector is an error: one with the head of the root selector goes into the root block, and one with a different head is a second root selector. A selector in a top-level `@media`, `@supports`, `@container` or `@layer` block is a top-level selector, so the at-rule goes into the root block.
- `no-root-is-where` (project): It checks each CSS file but `src/index.css`. A top-level selector that starts with `:is(` or `:where(` is an error, because the list hides a second root selector from `single-root-selector`.
- `global-prefix` (project): It checks each `index.css` in `src/component`. The root selector starts with a class name that has the `g-` prefix.
- `root-tag-sync` (project, `fe_structure` rule): It checks each CSS file in `src`, but not the files in `src/style`. The file has the name `index.css`, and the `index.tsx` in the same folder imports it as `./index.css`. In `src/component` and `src/page`, the root selector is an id or a class name, and it agrees with the root tag of the `index.tsx` in the same folder. The root tag is the first tag with a string `id` or a `class` in the JSX that the exported component returns. A tag of a component of the same file is the root tag of that component. The name of a `class` is its first class name: of a string, of a template literal, of a string `const` of the file, or of the first string of an array. A root tag with an `id` has no `class`. An ignore comment does not stop the rule.
- `page-root-selector` (project): It checks each CSS file in `src/page`. The path gives the name of the root selector. The names of the page folders, from the outermost page to the nearest page, are the first part, then `-page`. The outermost component of the page, in the page folder or in its `Main`, has an id. Each other component has a class: the names of its folders after `Main` in `kebab-case` come after `-page`. The name of the root page is `main`.

| File in `src/page` | Root selector |
|---|---|
| `login/Main/index.css` | `#login-page` |
| `login/Main/Form/index.css` | `.login-page-form` |
| `login/Main/Form/NameField/index.css` | `.login-page-form-name-field` |
| `user-layout/home/Main/index.css` | `#user-layout-home-page` |
| `user-layout/home/Main/Form/index.css` | `.user-layout-home-page-form` |
| `Main/Toast/index.css` | `.main-page-toast` |
