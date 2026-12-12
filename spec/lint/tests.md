# Tests

- `test-path`: A TypeScript test file in the source folder is an error.
- `test-crate-path`: The two rulesets run it. Only a file in the `tests` folder is checked. A `use` and a path that start with `super` are each an error. `pub(super)` is not an error.
- `test-mod`: Only the `project` ruleset runs it. A test module is a `mod` at the top level with a `cfg` that names `test`. Its name is `test`, and it is the last item of the file. A file in the `tests` folder is not checked.
- The parsed Rust file keeps the name and the place of each test module at the top level, because the walk removes the test items before a rule runs.
