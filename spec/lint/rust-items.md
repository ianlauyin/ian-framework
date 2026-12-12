# Rust items

- `impl-order`: The inherent impl is before the trait impls.
- `inherent-impl`: An inherent impl is in the file that defines the type.
- `private-static`: A static is private. A static with a visibility is an error.
- `cfg-on-mod`: The two rulesets run it. A `cfg` that has `target_os` at any depth is checked. `cfg_attr` is not checked. The attribute can be on a `mod` line or on an inline module. In `main.rs` directly in the src folder, the attribute can also be on one block. A second block in `main.rs` is an error with a different message. Each other place is an error. A test file is checked.
- `serde-rename-all`: Only the `project` ruleset runs it. A struct with named fields and an enum that derive `Serialize` or `Deserialize` have `rename_all` in a `serde` attribute. The value is not checked. A struct with no named field is not checked. A test file is not checked.
