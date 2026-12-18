# Comments

`no-comment` checks each comment of each checked file: TypeScript, CSS, and Rust, in `src` and in `tests`. The two rulesets run it.

- A comment is an error. The code shows its intent with a name, and a fact goes to the spec.
- `no-comment-ignore: <text> --<reason>` is permitted. The text is not empty. The reason is one of `external-fact`, `product-decision`, `ui-behaviour`, `business-rule`, and `architecture`.
- In TypeScript and Rust, a `no-comment-ignore` comment is a line comment. Between JSX tags it is `{/* ... */}`. In CSS it is a block comment, because CSS has no line comment.
- A comment that starts with `TODO` is permitted.
- A tool directive is permitted: a comment that starts with `biome-ignore`, `@vitest-environment`, `@ts-expect-error`, `ian-project-lint-ignore`, `stylelint-disable`, or `stylelint-enable`.
- A Rust doc comment (`///`, `//!`, `/** */`, `/*! */`) is a comment, and it cannot be a `no-comment-ignore` comment. A comment in a test item of a source file is checked.
- An `ian-project-lint-ignore` comment cannot stop the rule, because its reason is free text. `rule/check.rs` runs the rule after it applies the ignore comments.
- `rule/no_comment.rs` has the check of the text of one comment. Each of `css`, `ts`, and `rs` has a `no_comment` rule file that gives its comments to that check.
- `syn` does not keep a comment, so `file/rs/comment.rs` reads the text of a Rust file. It skips each string, each raw string, and each character literal, and it reads a block comment in a block comment.
- The `lint` crate is not a checked package, so its own comments are not checked.
