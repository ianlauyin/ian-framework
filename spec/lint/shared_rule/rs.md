# Shared Rust rules

## `cfg-on-mod`

- It checks only the files in `src`. A `cfg` that has `target_os` at any depth is checked. `cfg_attr` is not checked. The attribute can be on a `mod` line or on an inline module. In `main.rs` directly in the src folder, the attribute can also be on one block. A second block in `main.rs` is an error with a different message. Each other place is an error.

## `exception-code`

- It checks only the files in `src`. A string literal error code in `exception!` is an error.

## `import-group-order`

- The groups are the other crates, then `ian_framework_rs`, then `crate`, then `super`, `self`, and the child modules. A child module is a `mod` in the same item list.
- A private `use` and a re-export are each checked on their own. A `use` in an inline module is checked. A `use` in a function body is not checked. A `use` that starts with braces or with `*` is not checked. The order in one group and an empty line between the groups are not checked.
- Put an empty line between the groups. `rustfmt` sorts each block of imports on its own, and in one block it moves `super` above `crate`.
- `rustfmt` writes one `use` for each name. Run `cargo fmt -- --config imports_granularity=Item`. Stable `rustfmt` obeys this setting only on the command line, not in `rustfmt.toml`, and ignores it when `reorder_imports` is `false`.
- This rule permits a path that starts with `super` in each file. `api-type-import` of `ian-lint` stops it for a type of the API (`../linter/project/rs.md`).

## `no-import-alias`

- An alias on an import is an error. If two items have the same name, the code uses the full path of one of them and does not import it. `as _` is not an alias. A re-export with a new name is permitted. A `use` in a function body is checked.

## `no-serde-flatten-skip`

- A `serde` attribute with `flatten`, `skip`, `skip_serializing`, `skip_deserializing`, or `skip_serializing_if` is an error, on a field and on an enum variant. A type shows all the keys and the values of its JSON, so `api-sync` and `shared-type-sync` can compare them with the frontend. For a value that is not in the JSON, use a different type. An attribute in `cfg_attr` is not checked.

## `result-type`

- A fallible function returns `Result<T, Exception>`. A `Result` with no type argument is an error. An error type in parentheses, such as `Result<T, (Exception)>`, is an error.
- It checks a function at the top level, a method of an inherent impl, and a method of a trait definition. A method of a trait impl is not checked. It reads each `Result` at each depth of the return type, such as the `Result` in `impl Future<Output = Result<T, E>>`, `Pin<Box<dyn Stream<Item = Result<T, E>>>>`, and `Option<Result<T, E>>`.
- A function that must return a different error type for an external crate has an ignore comment (`ian-lint-ignore --rule result-type: <why>`): `broadcast_sse`, and the functions of the macro crate that return `syn::Result`.

## `test-mod-name-and-place`

- A test module is an inline `mod` at the top level with a `cfg` that names `test`. A `mod tests;` line that declares the test folder in the src folder is not checked. Its name is `test`, and it is the last item of the file. A file in the `tests` folder is also checked.
- The parsed Rust file keeps the name and the place of each test module at the top level, because the parse removes the test items before a rule runs.

## `type-impl-group`

- A struct or enum, public or private, is one group: the definition, the inherent impl, then the trait impls. A function or a different struct or enum in the group is an error. Other items, such as a `const`, can be in the group. The rule checks only the impls in the same module as the definition.
