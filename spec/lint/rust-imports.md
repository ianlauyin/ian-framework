# Rust imports

- `import-order`: The groups are the other crates, then `ian_framework_rs`, then `super`, `self`, and the child modules, then `crate`. A child module is a `mod` in the same item list.
- `import-order`: A private `use` and a re-export are each checked on their own. A `use` in an inline module is checked. A `use` in a function body is not checked. A `use` that starts with braces or with `*` is not checked. The order in one group and an empty line between the groups are not checked.
- `no-nested-import`: A path or braces in the braces of a `use` is an error. A name, a rename, and `*` can be in the braces. Each `use` is checked, also a `use` in a function body.
- `no-self-import`: The two rulesets run it. `self` in the braces of a `use` is an error. A `use` that starts with `self::` is not an error. A `use` in a function body and a test file are checked.
- `no-framework-alias`: Only the `project` ruleset runs it. An alias on an `ian_framework_rs` import is an error. `as _` is not an alias. A `use` in a function body and a test file are checked.
- `super-path`: A `super::super` path is an error.
- `ops-import`: Only the `project` ruleset runs it. A `use` and a path that start with `crate::ops` are each an error outside the `ops` module. The `ops` module is the `ops` folder and `ops.rs` directly in the src folder. `main.rs` directly in the src folder is not checked. A path that starts with `super` is not checked. A test file is not checked.
- `single-import`: Only the `project` ruleset runs it. A `use` with braces is an error, also with one name in the braces. `*` is permitted. Each `use` is checked, also a `use` in a function body and in a test file.
- `no-super`: Only the `project` ruleset runs it. A `use` and a path that start with `super` are each an error in each file. `pub(super)` is not an error.
