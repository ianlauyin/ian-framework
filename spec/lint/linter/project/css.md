# CSS rules of `ian-lint`

Biome checks the format and the declarations of the CSS.

The root selector of a file is its first selector.

## `nested-selector`

- It checks each CSS file. A nested selector starts with a class name, an id, a combinator (`>`, `+`, `~`), or `&`. `&:where(&)`, `& .a`, `& div`, a selector that starts with `:`, and a tag or attribute selector are errors. A top-level selector is not checked.

## `root-selector-name`

- It checks each `index.css` in `src/component`. The root selector starts with a class name that has the `g-` prefix.
- It also checks each CSS file in `src/page`. The path gives the name of the root selector. The name of the nearest page folder is the first part, then `-page`. The outermost component of the page, in the page folder or in its `Main`, has an id. Each other component has a class: the names of its folders after `Main` in `kebab-case` come after `-page`. The name of the root page is `main`. `unique-page-name` makes sure no two pages have the same name (`fe_structure.md`).

| File in `src/page` | Root selector |
|---|---|
| `login/Main/index.css` | `#login-page` |
| `login/Main/Form/index.css` | `.login-page-form` |
| `login/Main/Form/NameField/index.css` | `.login-page-form-name-field` |
| `user-layout/home/Main/index.css` | `#home-page` |
| `user-layout/home/Main/Form/index.css` | `.home-page-form` |
| `Main/Toast/index.css` | `.main-page-toast` |

## `single-root-selector`

- It checks each CSS file but `src/index.css`, which has the global styles. Each other top-level selector is an error: one with the head of the root selector goes into the root block, and one with a different head is a second root selector. A selector in a top-level `@media`, `@supports`, `@container` or `@layer` block is a top-level selector, so the at-rule goes into the root block. A top-level selector that starts with `:is(` or `:where(` is an error, also as the root selector, because the list can hide a second root selector.
