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
- After a refactor, do the steps in "Rust workspace". Then go to the folder of the crate that you changed, `framework_rs/` or `framework_rs_macros/`, and run `cargo run --quiet -p ian-lint-framework-rs`. Correct all the errors that it shows.

### Rust workspace

The root `Cargo.toml` is the workspace of `framework_rs`, `framework_rs_macros`, and the crates of `lint/`.

- After a refactor of a crate, run these commands at the root. Correct all the errors that they show.
  1. `cargo fmt --all -- --config imports_granularity=Item`
  2. `cargo clippy --workspace --all-targets --all-features -- -D warnings`
  3. `cargo test --workspace --all-features`
