# Rust env and config

- `env-name`: It finds an env value and an env-name literal. A test file can read an env value and can contain an env-name literal. The framework ruleset allows `GOOGLE_CLOUD_PROJECT` under `gcp`. The project ruleset allows no env name.
- `std-env`: Only the `project` ruleset runs it. A `use` and a path that start with `std::env` are each an error. No file is allowed, also `config.rs` and `env.rs`. A test file is not checked.
- `config-import`: Only the `project` ruleset runs it. The framework env helpers and Secret Manager are allowed only in `config.rs` and `log_config.rs` directly in the src folder. `log_config.rs` reads the log settings, so the logger can start before the app config is read.
- `config-import`: A path that starts with `ian_framework_rs::env` is an error. `secret_manager` or `SecretManager` directly after `gcp` is an error. `std::env` is not checked, because `env-name` checks it. A `use` that ends with `*` is checked only to the `*`. A test file is not checked.
