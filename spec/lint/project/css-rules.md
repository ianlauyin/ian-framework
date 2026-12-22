# CSS rules

Stylelint checks the format of the CSS, such as the empty line before a rule.

- The root selector of a file is its first selector.
- `nested-selector` (shared): A nested selector starts with a class name, an id, a combinator (`>`, `+`, `~`), or `&`. `&:where(&)`, `& .a`, `& div`, a selector that starts with `:`, and a tag or attribute selector are errors. A top-level selector is not checked.
- `single-root-selector` (project): It checks each `index.css` in `src/component` and in `src/module`, and each CSS file in `src/page`. Each other top-level selector is an error: one with the head of the root selector goes into the root block, and one with a different head is a second root selector. A selector in a top-level `@media`, `@supports`, `@container` or `@layer` block is a top-level selector, so the at-rule goes into the root block.
- `global-prefix` (project): It checks each `index.css` in `src/component`. The root selector starts with a class name that has the `g-` prefix.
- `page-css` (project): It checks each CSS file in `src/page`. The root selector starts with the id `#{page}-page`. The page is the nearest page folder of the file. For a file of the root page, the id is `#main-page`. A class and the id of a parent page are errors.
- `component-root-tag` (project, folder rule): It checks each `index.css` in `src/component`. The root selector is an id or a class name, and it is the name of the root tag of the `index.tsx` in the same folder. The root tag is the first tag with a string `id` or a `class` in the JSX that the exported component returns. A tag of a component of the same file is the root tag of that component. The name of a `class` is its first class name: of a string, of a template literal, of a string `const` of the file, or of the first string of an array. A root tag with an `id` has no `class`. An `index.css` with no `index.tsx` is an error. An ignore comment does not stop the rule.
- `css-import` (project, folder rule): A CSS file in the src folder has the name `index.css`, and the `index.tsx` in the same folder imports it as `./index.css`. The CSS files in `style` directly in the src folder are not checked.
