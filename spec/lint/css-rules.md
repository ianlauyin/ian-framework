# CSS rules

- An id selector and descending specificity are not checked. Only `css-class-prefix` checks a class name.
- `empty-line-before`: The first node of a file is not checked. The first child of a block and a rule after a single-line comment have no empty line before them.
- `selector-nested-pattern`: Each selector in a list is checked on its own. A rule in an at-rule is not checked.
- `single-root`: Only the `project` ruleset runs it. It checks each `index.css`, but not the `index.css` directly in the src folder. Each selector in a list is one root selector. A rule in an at-rule is not a root selector.
