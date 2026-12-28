# CSS parser

- The parser reads the CSS as text. It has no parser crate.
- A CSS file gives a flat list of the selectors of all style rules at all nesting levels, in the order of the source. Each selector of a selector list is one item.
- A selector has its line, its column, its depth, and its head. The depth is the number of style rules that the selector is in: 0 at the top level. The head is the first simple selector: an id, a class, a combinator, `&`, an `:is()` or `:where()` list, a different pseudo-class, or a tag. For `&`, the head also tells what comes after it: nothing, a compound part (`&.a`, `&:hover`), a combinator, `&:where(&)`, a descendant name (`& .a`), or a descendant tag (`& div`).
- A top-level `@media`, `@supports`, `@container` or `@layer` block is not a level: a selector in it has the depth 0.
- The style rules in each other at-rule, such as `@keyframes` or `@font-face`, are not read.
- A comma in parentheses or in brackets does not divide a selector list.
- A comment or a string that is not closed, a `}` with no `{`, and a `{` that is not closed are parse errors.
- A CSS file also gives the custom properties that it declares and the custom properties that it uses, at all levels and in all at-rules. `--name: value` and `@property --name` declare a property. Each `var(--name)` is a use, with its line and its column.
- The file data does not have the comments, the other declarations, or the empty lines. Biome checks the declarations.
