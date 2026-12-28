# Rust rules of `ian-lint`

`no-comment` is in `no-comment.md`.

## `config-access`

- `std::env` is an error in each file.
- `ian_framework_rs::env`, `ian_framework_rs::config`, and Secret Manager are allowed only in `config.rs` and `log_config.rs` directly in the src folder. Thus `#[derive(Config)]` and `load_config` are also only in these files. `log_config.rs` reads the log settings, so the logger can start before the app config is read.
- Secret Manager is `SecretManager` or `secret_manager` in `ian_framework_rs::gcp`, and `gcp::SecretManager`. Trade-off: a `use` of `ian_framework_rs::*` or of `ian_framework_rs::gcp::*` is not found.
- The rule does not check `env!` and `option_env!`, because the compiler reads these values.

## `no-panic`

The rule is the same as `no-panic` of the framework linter (`../framework_rs/rs.md`), with this exception:

- It does not check `src/lib.rs`, so `src/lib.rs` is the only file of a project that can stop the process. `main.rs` is checked.

## `ops-import`

- A `use` and a path that start with `crate::ops` are each an error outside the `ops` module. The `ops` module is the `ops` folder and `ops.rs` directly in the src folder. `main.rs` directly in the src folder is not checked. A path that starts with `super` is not checked.
