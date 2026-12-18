# Inline rule suppression

- `ian-project-lint-ignore <rule>: <reason>` in a comment stops that rule on one line. The reason is necessary: a comment with no `:` stops no rule.
- A comment after code stops the rule on its own line. A comment that is alone on its line stops the rule on the next line.
- The comment works in a TypeScript file, a CSS file, and a Rust file. It cannot stop a folder rule that reports a folder or a file at line 1, or a diagnostic of a different line. It stops `no-sibling-page-import`, which reports a line of a file.
- The comment does not stop a diagnostic of Biome or Stylelint.
- The comment does not stop `no-comment`, because its reason is free text.
