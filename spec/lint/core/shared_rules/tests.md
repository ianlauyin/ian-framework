# Tests

- `test-location` (shared, folder rule): A TypeScript test file has `.test.` or `.spec.` in its name. It is in the `tests` folder next to `src`, and its folder path in `tests` is a folder path that exists in `src`: the test of `src/util/format.ts` is `tests/util/format.test.ts`.
- `test-mod`: A test module is an inline `mod` at the top level with a `cfg` that names `test`. A `mod tests;` line that declares the test folder in the src folder is not checked. Its name is `test`, and it is the last item of the file. A file in the `tests` folder is also checked.
- The parsed Rust file keeps the name and the place of each test module at the top level, because the parse removes the test items before a rule runs.
