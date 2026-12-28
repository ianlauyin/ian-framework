# Ignore comment

- `ian-lint-ignore --rule <rule-id>: <why>` in a comment stops that rule on one line. The `<why>` text is necessary: a comment with no text after the `:` stops no rule.
- A comment after code stops the rule on its own line. A comment that is alone on its line stops the rule on the next line.
- The comment works in a TypeScript file, a CSS file, and a Rust file. It cannot stop a structure rule that reports a folder or a file at line 1, a rule that reports the file and not a line, such as `file-name`, or a diagnostic of a different line. It does not stop a cross rule: `ajax-backend-sync`, `error-message-sync`, `shared-type-sync`, or `view-sync`.
- The comment does not stop a diagnostic of Biome.
- The comment does not stop `log-usage`, `plain-serde-type`, `root-tag-sync`, or `no-undeclared-custom-property`.
- The same marker with a different reason, `ian-lint-ignore --<reason>: <why>`, stops no rule. It is a comment that `no-comment` permits (`../linter/project/no-comment.md`).
