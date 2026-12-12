# Tests

- `test-path`: A TypeScript test file in the source folder is an error.
- `test-crate-path`: The two rulesets run it. Only a file in the `tests` folder is checked. A `use` and a path that start with `super` are each an error. `pub(super)` is not an error.
