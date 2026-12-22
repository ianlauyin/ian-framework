# Framework

Write all text in ASD-STE100 (Simplified Technical English).

This repository is the framework.
Do not put business logic in this repository.

## Spec

- When you look for spec, check `spec/catalog.md`.
- When you change the code or the design, update `spec/` in the same change.

## Debugging

When you fix a bug or find the cause of an error, give evidence for each claim.

## Coding style

- Performance, efficiency, and simplicity are more important than strict correctness and defensive design. Tell me when there is a trade-off.
- Write only the comments that are necessary. A comment gives the intent or a behaviour that is not obvious.
- Write simple code. Do not add encapsulation or abstraction that is not necessary.

### framework_fe

- After a refactor:
  1. Go to `framework_fe/`.
  2. Run `pnpm format --write`.
  3. Run `pnpm check`. Correct all the errors that it shows.

### framework_rs

- Use JSON for the request and the response. Use a different format only for a route that needs a body that is not JSON.
- Do not put a secret, a token, a query string, or an env value in a log message or an error message.
- After a refactor:
  1. Go to `framework_rs/`.
  2. Run `cargo fmt`, `cargo clippy -- -D warnings`, and `cargo test`. Correct all the errors that they show.
  3. Run `cargo run --manifest-path ../lint/Cargo.toml --quiet --bin ian-lint-framework-rs`. Correct all the errors that it shows.
  4. For a change in `framework_rs/macros/`, go to that folder and run `cargo run --manifest-path ../../lint/Cargo.toml --quiet --bin ian-lint-framework-rs`.

### lint

- After a refactor:
  1. Go to `lint/`.
  2. Run `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, and `cargo test`. Correct all the errors that they show.
