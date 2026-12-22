# Linters and rule lists

- There are three linters. Each one is a program that checks one package or one crate.
  - `ian-lint-framework-fe` checks `framework_fe`.
  - `ian-lint-framework-rs` checks a Rust crate of the framework: `framework_rs`, and `framework_rs/macros`.
  - `ian-lint` checks a project: a frontend package or a backend crate that uses the framework. The package name is `ian-lint`, so `cargo install ... ian-lint` installs the project linter.
- There is no configuration file. Each folder of `shared_rules` in `core` has one set, `RULES` in its module file, with rules that are the same in each linter. `SHARED_RULES` in `core/src/lint/shared_rules.rs` joins these sets, and `core` always runs it. `RULES` in the `lib.rs` of a linter has only the rules that the linter adds.
- `env-name`, `std-env`, `file-name`, and `function-form` are not shared rules, because they are not the same in each linter. Each linter that uses one of them has its own rule file with its exceptions. When you correct one of these rules, also correct it in the other linter.
- A shared rule runs only on the files of its language, so each linter can run all the shared sets.
- `ian-lint-framework-rs` has exceptions in two rules:
  - `env-name`: it allows `GOOGLE_CLOUD_PROJECT` under `gcp`.
  - `std-env`: it allows `env.rs` directly in the src folder.
- These rules from the older linter are project rules, because they read the structure of a project: the rules for `module`, `page`, `component`, `util/ajax`, `router`, and `error_message`. The framework has the code that sends a request and reads the browser storage, so `no-browser-io` and `ajax-call-place` are also project rules.
- `component-signature` and `jsx-prop-read` are project rules: the framework is generic, and its props types are type parameters.
- The project linter also checks the two sides of a project against each other. The frontend package is the folder `frontend` and the backend crate is the folder `backend`, and the two folders have the same parent. When the root is one of them and the other folder exists, the linter reads the other folder and runs the cross rules. A file of the other folder that the linter cannot read gives one `other-side` diagnostic, and the cross rules do not run. A root with a `package.json` is the frontend.
- A cross rule runs in the run of each side, so a cross error shows in the two runs. The path of a file of the other side starts with `..`.
