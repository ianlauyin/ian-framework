# CSS class prefix

`css-class-prefix` checks the class names in `component` and in `page` directly in the src folder. Only the `project` ruleset runs it.

- In a component, the name is the folder directly in `component`, in kebab-case. The root selector of a file directly in that folder is `.g-{name}`. The root selector of a deeper file is one class that starts with `g-{name}-`. Each other class starts with `g-`.
- A page folder is a folder below `page` with a name that starts with a lowercase letter. A page name is the name of a page folder, or the part of that name after a `-`.
- In a page, the root selector is the id `#{page}-page`, or one class that starts with `{page}-page-`. The root selector `.{page}-page` is an error. Each other class starts with the `{page}-page-` of the root selector or with `g-`.
- A file below `page` that has no page folder is not checked. An id in a nested selector is not checked.
- The rules in `@media`, `@supports`, `@container`, and `@layer` are checked. The rules in each other at-rule are not checked.
- When a root selector is an error, the rules in its block are not checked.
