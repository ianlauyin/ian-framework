# CSS parser

- The parser reads the CSS as text. It has no parser crate.
- A CSS file gives a flat list of the selectors of all style rules at all nesting levels, in the order of the source. Each selector of a selector list is one item.
- A selector has its line, its column, its depth, and its head. The depth is the number of style rules that the selector is in: 0 at the top level. The head is the first simple selector: an id, a class, a combinator, `&`, a pseudo-class, or a tag. For `&`, the head also tells what comes after it: nothing, a compound part (`&.a`, `&:hover`), a combinator, `&:where(&)`, a descendant name (`& .a`), or a descendant tag (`& div`).
- A top-level `@media`, `@supports`, `@container` or `@layer` block is not a level: a selector in it has the depth 0.
- The style rules in each other at-rule, such as `@keyframes` or `@font-face`, are not read.
- A comma in parentheses or in brackets does not divide a selector list.
- A comment or a string that is not closed, a `}` with no `{`, and a `{` that is not closed are parse errors.
- A CSS file also gives a flat list of its comments. Each comment has its text, its line, and its column.
- The file data does not have the declarations or the empty lines. Stylelint checks these.
