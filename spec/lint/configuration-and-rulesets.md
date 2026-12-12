# Configuration and rulesets

- `ruleset` is `framework` or `project`. The two rulesets run the same rules, with these differences:
  - `env-name`: the framework ruleset allows `GOOGLE_CLOUD_PROJECT` under `gcp`.
  - `std-env`: the framework ruleset allows `env.rs` directly in the src folder.
  - `no-browser-io` and `ajax-call-place`: only the `project` ruleset runs them, because the framework has the code that sends a request and reads the browser storage.
- Most rules examine a path of a project, such as `module`, `page`, or `router/api`, so they find nothing in a package that has no such folder.
- `ts` and `rs` each have the lists `FRAMEWORK_RULES` and `PROJECT_RULES`. `css` has the list `RULES`. `folder` has `FE_RULES`, `BE_RULES`, and `ALL_RULES`.
- `no-comment` is in no list: `rule/check.rs` runs it after the ignore comments are applied.
- The `lint.config.json` of the framework has `framework_rs` and `framework_rs/macros` as Rust packages.
- The key of the frontend package paths is `fe`. The key of the Rust package paths is `be`. A path is a package folder.
- A package path that is not a folder is a failure.
