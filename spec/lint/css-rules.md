# CSS rules

Stylelint checks the format of the CSS, such as the empty line before a rule.

- The root selector of a file is its first selector.
- `nested-selector`: The two rulesets run it. A nested selector starts with a class name, an id, a combinator (`>`, `+`, `~`), or `&`. `&:where(&)`, a selector that starts with `:`, and a tag are errors. A top-level selector is not checked. The rule does not check `& .a`, `& div` and `& > .a`: `relative-selector-nesting-notation` of Stylelint checks them.
- `single-root-selector`: Only the `project` ruleset runs it. It checks each `index.css` in `component` and in `module` directly in the src folder. Each top-level selector has the head of the root selector, and it is only the head when the root selector is only the head. A top-level `@media`, `@supports`, `@container` or `@layer` block can contain the root selector again.
- `global-prefix`: Only the `project` ruleset runs it. It checks each `index.css` in `component` directly in the src folder. The root selector starts with a class name that has the `g-` prefix.
- No rule checks the CSS files in `page`.
