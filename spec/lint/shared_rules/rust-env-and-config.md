# Rust env and config

- `env-name`: It finds an env value and an env-name literal. The framework form allows `GOOGLE_CLOUD_PROJECT` under `gcp`. The project form allows no env name.
- `std-env`: A `use` and a path that start with `std::env` are each an error. In the project form no file is allowed, also `config.rs` and `env.rs`. The framework form allows `env.rs` directly in the src folder, because it has the env helpers.
- `config-import`: The framework env helpers and Secret Manager are allowed only in `config.rs` and `log_config.rs` directly in the src folder. `log_config.rs` reads the log settings, so the logger can start before the app config is read.
- `config-import`: A path that starts with `ian_framework_rs::env` is an error. A path that starts with `ian_framework_rs::config::env` or `ian_framework_rs::config::secret` is an error, because only `#[derive(Config)]` calls these functions. `secret_manager` or `SecretManager` directly after `gcp` is an error. `std::env` is not checked, because `env-name` checks it. A `use` that ends with `*` is checked only to the `*`.
