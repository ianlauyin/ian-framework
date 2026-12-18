# Rust imports

- `import-order`: The groups are the other crates, then `ian_framework_backend`, then `super`, `self`, and the child modules, then `crate`. A child module is a `mod` in the same item list.
- `import-order`: A private `use` and a re-export are each checked on their own. A `use` in an inline module is checked. A `use` in a function body is not checked. A `use` that starts with braces or with `*` is not checked. The order in one group and an empty line between the groups are not checked.
- `no-framework-alias`: An alias on an `ian_framework_backend` import is an error. `as _` is not an alias. A `use` in a function body and a test file are checked.
- `ops-module-import-scope`: A `use` and a path that start with `crate::ops` are each an error outside the `ops` module. The `ops` module is the `ops` folder and `ops.rs` directly in the src folder. `main.rs` directly in the src folder is not checked. A path that starts with `super` is not checked. A test file is not checked.
- `one-name-per-use`: A `use` with braces is an error, also with one name in the braces. Thus `self` in braces and a path in braces are errors. `*` is permitted. Each `use` is checked, also a `use` in a function body and in a test file.
- A path that starts with `super` is permitted in each file.
