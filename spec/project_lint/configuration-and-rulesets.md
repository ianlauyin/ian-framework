# Configuration and rulesets

- `ruleset` is `framework` or `application`. The two rulesets run the same rules, with these differences:
  - `framework-environment-access`: the framework ruleset allows `GOOGLE_CLOUD_PROJECT` under `gcp`.
  - `no-direct-std-env-read`: the framework ruleset allows `env.rs` directly in the src folder.
  - `no-direct-browser-http-or-storage` and `api-client-import-location`: only the `application` ruleset runs them, because the framework has the code that sends a request and reads the browser storage.
- Most rules examine a path of a project, such as `module`, `page`, or `router/api`, so they find nothing in a package that has no such folder.
- `ts` and `rs` each have the lists `FRAMEWORK_RULES` and `APPLICATION_RULES`. `css` has the list `RULES`. `cross_file` has `FRONTEND_RULES`, `BACKEND_RULES`, and `CROSS_STACK_RULES`.
- `no-comment` is in no list: `rule/check.rs` runs it after the ignore comments are applied.
- The `project-lint.json` of the framework has `backend` and `backend/derive` as Rust packages.
- The key of the frontend package paths is `frontend`. The key of the Rust package paths is `backend`. A path is a package folder.
- A package path that is not a folder is a failure.
