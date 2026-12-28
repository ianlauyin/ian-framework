# `no-comment`

`no-comment` checks each comment of a TypeScript file in `src` and of each checked Rust file. It is a project rule: only `ian-lint` runs it, and the framework linters do not check the comments of the framework. It does not check a CSS file.

- A comment is an error. The code shows its intent with a name, and a fact goes to the spec.
- `ian-lint-ignore --<reason>: <why>` is permitted. The reason is one of `rule`, `external-fact`, `product-decision`, `ui-behaviour`, `business-rule`, and `architecture`. The `<why>` text is not empty.
- The reason `rule` has a rule id: `ian-lint-ignore --rule <rule-id>: <why>`. It is the comment that stops a rule (`../../core/ignore-comment.md`). A rule id after a different reason is an error.
- In TypeScript and Rust, the comment is a line comment. Between JSX tags it is `{/* ... */}`.
- A comment that starts with `TODO` is permitted.
- A tool directive is permitted: `biome-ignore` in TypeScript. `@ts-expect-error` and `@vitest-environment` are not permitted in `src`.
- A Rust doc comment (`///`, `//!`, `/** */`, `/*! */`) is a comment, and it cannot be an ignore comment. A comment in a test item is checked.
- An ignore comment with `--rule no-comment` stops the rule on one line, the same as for each other rule.
- Each of `ts` and `rs` in `linter/project/src/rule` has a `no_comment` rule file with its own check of the text of a comment. Each file has its own `RULE`, with the same ID and the same reason. When you change one file, change the other.
- `syn` does not keep a comment, so `core/src/file/rs/comment.rs` reads the text of a Rust file. It skips each string, each raw string, and each character literal, and it reads a block comment in a block comment.
- `lint/` is not a checked package, so its own comments are not checked.
