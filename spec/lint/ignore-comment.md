# Ignore comment

- `ian-lint-ignore <rule>: <reason>` in a comment stops that rule on one line. The reason is necessary: a comment with no `:` stops no rule.
- A comment after code stops the rule on its own line. A comment that is alone on its line stops the rule on the next line.
- The comment works in a TypeScript file, a CSS file, and a Rust file. It cannot stop a folder rule, or a diagnostic of a different line.
