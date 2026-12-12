# File place and test files

- A file in `tests` adjacent to the src folder has a place in the `tests` folder and is a test file.
- The module file of a folder directly in the src folder is in that folder. That module file is adjacent to the folder and has the name of the folder, so `tests.rs` is a test file.
- A Rust file that is not a test file can contain test items. A test item is an item at the top level or in an inline module with a `cfg` that names `test` or with an attribute that has the last segment `test`, `rstest`, or `test_case`. A `test` in `not(...)` is not a test. No Rust rule checks a test item in a file that is not a test file.
- The frontend rules `ajax-name`, `capture-action-name`, `component-folder`, `declaration-order`, `module-import`, `module-registration`, `module-shape`, `no-arrow-method`, `override-method-order`, `page-action-first`, `page-context`, `page-import`, `private-method-order`, and `test-path` do not check a test file.
