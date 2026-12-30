# Rust rules of `ian-lint`

`no-comment` is in `no-comment.md`.

## `api-type-import`

- The rule checks each file below `src/router/api` and below `src/shared_type`. A `use` at the top level of the file that starts with `super` or `self` and imports a type is an error. Write the path from `crate`.
- The reason: `api-sync` and `shared-type-sync` find the file of a type only from a `crate` path (`project_structure.md`).
- A type is a name in `PascalCase`. A `*` is also an error, because it can import a type. An import of a function or a module is permitted. Trade-off: a constant with a name of one word, such as `LIMIT`, is also an error.
- A `use` in a `mod` is not checked, so a test module can have `use super::*`.
- Trade-off: a type that the file names through a module, such as `client::Client` after `use super::client`, is not found.

## `config-access`

- `std::env` is an error in each file.
- `ian_framework_rs::env`, `ian_framework_rs::config`, and Secret Manager are allowed only in `config.rs` and `log_config.rs` directly in the src folder. Thus `#[derive(Config)]` and `load_config` are also only in these files. `log_config.rs` reads the log settings, so the logger can start before the app config is read.
- Secret Manager is `SecretManager` or `secret_manager` in `ian_framework_rs::gcp`, and `gcp::SecretManager`. Trade-off: a `use` of `ian_framework_rs::*` or of `ian_framework_rs::gcp::*` is not found.
- The rule does not check `env!` and `option_env!`, because the compiler reads these values.

## `job-folder`

- The framework trait `ian_framework_rs::job::Job` is allowed only in the `job` module. The `job` module is the `job` folder and `job.rs` directly in the src folder. Thus each `impl Job` is in the `job` module.
- A `use` and a path that start with `ian_framework_rs::job::Job` are each an error outside the `job` module. `job::Job` is also an error, because it is the path after `use ian_framework_rs::job`. Trade-off: a `use` of `ian_framework_rs::job::*` is not found.
- `spawn` and `Schedule` of `ian_framework_rs::job` are allowed in each file, because the app starts its jobs in `lib.rs` or `main.rs`.

## `no-panic`

The rule is the same as `no-panic` of the framework linter (`../framework_rs/rs.md`), with this exception:

- It does not check `src/lib.rs`, so `src/lib.rs` is the only file of a project that can stop the process. `main.rs` is checked.

## `ops-import`

- A `use` and a path that start with `crate::ops` are each an error outside the `ops` module. The `ops` module is the `ops` folder and `ops.rs` directly in the src folder. `main.rs` directly in the src folder is not checked. A path that starts with `super` is not checked.

## `router-function-first`

`project_structure.md` tells which folder is the API router.

- The rule checks each file directly in the API router. It does not check `router/api.rs`.
- The router function is the function that makes the router of the feature. It is `pub(super)` and it is not `async`.
- The first function at the top level of the file is the router function. If it is not, the rule gives one diagnostic at the name of that function. The types and the `use` lines can be before the router function. A method of an `impl` and a function in a `mod` are not read.
- A file with no function at the top level is not an error.
- The rule does not read the name, the return type, or the body of the function. Trade-off: a `pub(super)` helper that is not `async` and does not make a router is also permitted as the first function.
