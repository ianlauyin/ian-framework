# Tests

- `typescript-test-location`: A TypeScript test file in the source folder is an error.
- `unit-test-module-layout`: A test module is an inline `mod` at the top level with a `cfg` that names `test`. A `mod tests;` line that declares the test folder in the src folder is not checked. Its name is `test`, and it is the last item of the file. A file in the `tests` folder is not checked.
- The parsed Rust file keeps the name and the place of each test module at the top level, because the walk removes the test items before a rule runs.
