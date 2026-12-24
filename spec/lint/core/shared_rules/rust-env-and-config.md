# Rust env and config

The framework linter and the project linter each have one rule. The two rules find a `use` and a path with `RsFile::uses_of`. They do not check `env!` and `option_env!`, because the compiler reads these values.

- `env-access` (`ian-lint-framework-rs`): `std::env` is allowed only in `src/env.rs`, which has the env helpers. A file in `tests/` is not checked, because a test can read a test URL or set an env value.
- `config-access` (project): `std::env` is an error in each file.
- `config-access` (project): `ian_framework_rs::env`, `ian_framework_rs::config`, and Secret Manager are allowed only in `config.rs` and `log_config.rs` directly in the src folder. Thus `#[derive(Config)]` and `load_config` are also only in these files. `log_config.rs` reads the log settings, so the logger can start before the app config is read.
- `config-access` (project): Secret Manager is `SecretManager` or `secret_manager` in `ian_framework_rs::gcp`, and `gcp::SecretManager`. Trade-off: a `use` of `ian_framework_rs::*` or of `ian_framework_rs::gcp::*` is not found.
