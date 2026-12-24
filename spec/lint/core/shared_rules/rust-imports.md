# Rust imports

- `import-group-order`: The groups are the other crates, then `ian_framework_rs`, then `crate`, then `super`, `self`, and the child modules. A child module is a `mod` in the same item list.
- `import-group-order`: A private `use` and a re-export are each checked on their own. A `use` in an inline module is checked. A `use` in a function body is not checked. A `use` that starts with braces or with `*` is not checked. The order in one group and an empty line between the groups are not checked.
- `import-group-order`: Put an empty line between the groups. `rustfmt` sorts each block of imports on its own, and in one block it moves `super` above `crate`.
- `no-import-alias`: An alias on an import is an error. If two items have the same name, the code uses the full path of one of them and does not import it. `as _` is not an alias. A re-export with a new name is permitted. A `use` in a function body is checked.
- `ops-import`: Only `ian-lint` has this rule. A `use` and a path that start with `crate::ops` are each an error outside the `ops` module. The `ops` module is the `ops` folder and `ops.rs` directly in the src folder. `main.rs` directly in the src folder is not checked. A path that starts with `super` is not checked.
- `rustfmt` writes one `use` for each name. Run `cargo fmt -- --config imports_granularity=Item`. Stable `rustfmt` obeys this setting only on the command line, not in `rustfmt.toml`, and ignores it when `reorder_imports` is `false`.
- A path that starts with `super` is permitted in each file.
