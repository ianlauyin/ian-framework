# Tests

- `test-path`: A TypeScript test file in the source folder is an error.
- `test-attr`: A Rust test is not outside the `tests` folder. `mod tests` in `lib.rs` or `main.rs` stays. A `cfg` that names `test` is a test. A `test` in `not(...)` is not a test. An attribute with the last segment `test`, `rstest`, or `test_case` is a test.
- `test-crate-path`: The two rulesets run it. Only a file in the `tests` folder is checked. A `use` and a path that start with `super` are each an error. `pub(super)` is not an error.
