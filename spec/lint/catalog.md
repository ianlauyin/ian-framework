The folders agree with the folders of `lint/`. The spec of a rule is in the file of its crate and its group, below a heading with the rule ID: the rule file `linter/project/src/rule/ts/ajax_import.rs` has its spec in `linter/project/ts.md`, and `shared_rule/src/rs/result_type.rs` has its spec in `shared_rule/rs.md`. The one exception is `no-comment`, which is in two groups and has its own file.

When two linters have a rule with the same ID, the file of the framework linter has the full spec, and the file of the project linter has only the differences.

| File | Scope |
|---|---|
| `linters-and-rule-lists.md` | The three linters, their rule lists, and the check of the frontend against the backend |
| `source-layout.md` | The crates of `lint/`, the layout of the rules, and the abstraction layer of the files |

## Core

| File | Scope |
|---|---|
| `core/biome.md` | How a linter runs Biome |
| `core/checked-files.md` | The root, the walk, the file tree, the read errors, and the test items |
| `core/css-parser.md` | The CSS parser and the selector data |
| `core/ignore-comment.md` | `ian-lint-ignore --rule`, the comment that stops a rule on one line |
| `core/program.md` | The program of a linter, its root, and the diagnostic output |
| `core/rust-macro-calls.md` | How the linter reads the code in a macro call |

## Shared rules

The crate is `shared_rule`.

| File | Rules |
|---|---|
| `shared_rule/fe_structure.md` | `nested-package`, `test-location` |
| `shared_rule/rs.md` | `cfg-on-mod`, `exception-code`, `import-group-order`, `no-import-alias`, `no-serde-flatten-skip`, `result-type`, `test-mod-name-and-place`, `type-impl-group` |
| `shared_rule/rs_structure.md` | `nested-crate`, `plain-serde-type` |
| `shared_rule/ts.md` | `all-static-class-private-helper`, `class-method-order`, `component-signature`, `function-in-object`, `image-import-name`, `no-assigned-function`, `no-import-meta-glob`, `single-method-class`, `type-assertion` |

## Framework linters

The crates are `linter/framework_fe` and `linter/framework_rs`.

| File | Rules |
|---|---|
| `linter/framework_fe/ts.md` | `file-name`, `top-level-name-case` |
| `linter/framework_rs/rs.md` | `env-access`, `no-panic` |

## Project linter

The crate is `linter/project`.

| File | Rules |
|---|---|
| `linter/project/css.md` | `nested-selector`, `root-selector-name`, `single-root-selector` |
| `linter/project/fe_structure.md` | `log-usage`, `no-lone-index`, `no-undeclared-custom-property`, `root-tag-sync`, `unique-page-name` |
| `linter/project/image.md` | `image-bytes` |
| `linter/project/no-comment.md` | `no-comment` for TypeScript and Rust, and the comments that it permits |
| `linter/project/project_structure.md` | `ajax-backend-sync`, `error-message-sync`, `shared-type-sync`, `view-sync` |
| `linter/project/rs.md` | `config-access`, `job-folder`, `no-panic`, `ops-import`, `router-function-first` |
| `linter/project/rs_structure.md` | `exception-message`, `json-camel-case`, `router-folder` |
| `linter/project/ts.md` | The import paths, `ajax-folder`, `ajax-import`, `component-props`, `file-name`, `framework-import`, `import-boundary`, `jsx-prop-read`, `module-definition`, `module-registration`, `no-direct-browser-io`, `page-action-read`, `page-context`, `page-main-folder`, `relative-import`, `solid-import`, `top-level-name-case`, `unrelated-page-import` |
