# Comments

`no-comment` checks each comment of a TypeScript file and a CSS file in `src`, and of each checked Rust file. The three linters run it.

- A comment is an error. The code shows its intent with a name, and a fact goes to the spec.
- `ian-lint-ignore --<reason>: <why>` is permitted. The reason is one of `rule`, `external-fact`, `product-decision`, `ui-behaviour`, `business-rule`, and `architecture`. The `<why>` text is not empty.
- The reason `rule` has a rule id: `ian-lint-ignore --rule <rule-id>: <why>`. It is the comment that stops a rule (`../core/ignore-comment.md`). A rule id after a different reason is an error.
- In TypeScript and Rust, the comment is a line comment. Between JSX tags it is `{/* ... */}`. In CSS it is a block comment, because CSS has no line comment.
- A comment that starts with `TODO` is permitted.
- A tool directive is permitted: `biome-ignore` in TypeScript, and `stylelint-disable` or `stylelint-enable` in CSS. `@ts-expect-error` and `@vitest-environment` are not permitted in `src`.
- A Rust doc comment (`///`, `//!`, `/** */`, `/*! */`) is a comment, and it cannot be an ignore comment. A comment in a test item of a source file is checked.
- An ignore comment cannot stop the rule.
- `shared_rules/src/ts/no_comment.rs` has the check of the text of one comment. Each of `css`, `ts`, and `rs` has a `no_comment` rule file that gives its comments to that check.
- `syn` does not keep a comment, so `core/src/file/rs/comment.rs` reads the text of a Rust file. It skips each string, each raw string, and each character literal, and it reads a block comment in a block comment.
- The `lint` workspace is not a checked package, so its own comments are not checked.
