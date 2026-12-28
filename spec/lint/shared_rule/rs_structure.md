# Shared backend structure rules

## `nested-crate`

- A `Cargo.toml` in a folder below the root is an error, because a crate must not be inside a crate. Put the crate in a folder next to the other crate, such as `framework_rs_macros` next to `framework_rs`. The walk obeys the ignore files, so a `Cargo.toml` in `target` is not checked.

## `plain-serde-type`

- It checks only the files in `src`. A serde type is a struct or an enum with `derive(Serialize)` or `derive(Deserialize)`.
- A serde type that is a tuple struct or a unit struct is an error. Use a struct with named fields, or use the inner type in the field.
- An impl of `Serialize` or `Deserialize` is an error. Use the derive.
- A type alias of the crate in the type of a field of a serde type is an error, at each depth. A type alias in other code is permitted. The rule compares only the name. Trade-off: a type with the same name as a type alias in a different file is also an error.
- Thus the definition of a type shows its JSON. The comparison of types with the frontend uses this rule: a type that a file imports from the crate is always a struct or an enum (`../linter/project/project_structure.md`).
- An ignore comment does not stop this rule. An attribute in `cfg_attr` is not checked.
