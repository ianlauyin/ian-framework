# Configuration and rulesets

- `ruleset` is `framework` or `project`. Each of `css`, `ts`, and `rs` has the lists `FRAMEWORK_RULES` and `PROJECT_RULES`. `folder` has `PROJECT_FE_RULES`, `PROJECT_BE_RULES`, and `PROJECT_ALL_RULES`: the `framework` ruleset has no folder rule.
- The key of the frontend package paths is `fe`. The key of the Rust package paths is `be`. A path is a package folder.
- A package path that is not a folder is a failure.
