# Linters and rule lists

- There are three linters. Each one is a program that checks one package or one crate.
  - `ian-lint-framework-fe` checks `framework_fe`.
  - `ian-lint-framework-rs` checks a Rust crate of the framework: `framework_rs`, and `framework_rs_macros`.
  - `ian-lint` checks a project: a frontend package or a backend crate that uses the framework. The package name is `ian-lint`, so `cargo install ... ian-lint` installs the project linter.
- There is no configuration file. Each folder of `shared_rules` in `core` has one set, `RULES` in its module file, with rules that are the same in each linter. `SHARED_RULES` in `core/src/lint/shared_rules.rs` joins these sets, and `core` always runs it. `RULES` in the `lib.rs` of a linter has only the rules that the linter adds.
- `const-name`, `file-name`, and `function-form` are not shared rules, because they are not the same in each linter. Each linter that uses one of them has its own rule file with its exceptions. When you correct one of these rules, also correct it in the other linter. For `file-name`, `TsFile::only_export` and `TsFile::only_component` in `core` find the export, so a rule file has only the path checks and the messages.
- `no-panic` is not a shared rule: the project linter does not check `src/lib.rs`, and the framework linter does. `RsFile::panic_sites` in `core` finds the code, so a rule file has only the path check and the messages.
- A rule runs only on its side, so each linter can run all the shared sets. The image, CSS, TypeScript, and `fe_structure` rules run on a frontend package. The Rust and `rs_structure` rules run on a backend crate. Trade-off: a Rust file in a frontend package, and an image, a CSS file, or a TypeScript file in a backend crate, are not checked.
- `ian-lint-framework-rs` adds two rules: `no-panic`, and `env-access`, which permits `std::env` only in `env.rs` directly in the src folder, and in `tests/`.
- These rules from the older linter are project rules, because they read the structure of a project: the rules for `module`, `page`, `component`, `util/ajax`, `router`, and `error_message`. The framework has the code that sends a request and reads the browser storage, so `no-browser-io` and `ajax-call-place` are also project rules.
- `jsx-prop-read` is a project rule: the framework is generic, and its props types are type parameters.
- All the CSS rules are project rules, because the framework has no CSS file.
- `config-access` is a project rule: `config.rs` and `log_config.rs` are files of an app, and the framework has the env helpers and Secret Manager.
- `ops-import` is a project rule: the `ops` module is a module of an app.
- `image-bytes` is a project rule, and there is no shared image rule.
- `no-comment` is a project rule: the code of the framework can have comments (`project/comments.md`).
- The project linter also checks the two sides of a project against each other. The frontend package is the folder `frontend` and the backend crate is the folder `backend`, and the two folders have the same parent. When the root is one of them and the other folder exists, the linter reads the other folder and runs the cross rules. A file of the other folder that the linter cannot read gives one `other-side` diagnostic, and the cross rules do not run. A root with a `package.json` is the frontend.
- A cross rule runs in the run of each side, so a cross error shows in the two runs. The path of a file of the other side starts with `..`.
