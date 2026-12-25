The folders agree with the crates of `lint/`. `core/shared_rules` is the module `core/src/lint/shared_rules`. It also has the spec of the four rules that two linters have in different forms (`linters-and-rule-lists.md`). A file with rules of two crates is in the folder of the crate that has most of its rules.

| File | Scope |
|---|---|
| `linters-and-rule-lists.md` | The three linters, their rule lists, and the check of the frontend against the backend |
| `source-layout.md` | The crates of `lint/`, the layout of the rules, and the abstraction layer of the files |

## Core

| File | Scope |
|---|---|
| `core/biome-and-stylelint.md` | How a linter runs Biome and Stylelint |
| `core/checked-files.md` | The root, the walk, the file tree, and the read errors |
| `core/css-parser.md` | The CSS parser and the selector data |
| `core/ignore-comment.md` | `ian-lint-ignore --rule`, the comment that stops a rule on one line |
| `core/program.md` | The program of a linter, its argument, and the diagnostic output |
| `core/rust-macro-calls.md` | How the linter reads the code in a macro call |

## Shared rules

| File | Scope |
|---|---|
| `core/shared_rules/class-method-order.md` | `class-method-order` |
| `core/shared_rules/file-place-and-test-files.md` | The place of a file, the test files, the test items, `file-name`, and `nested-package` |
| `core/shared_rules/rust-env-and-config.md` | `env-access` and `config-access` |
| `core/shared_rules/rust-errors.md` | `result-type`, `exception-code`, and `no-panic` |
| `core/shared_rules/rust-imports.md` | `import-group-order`, `no-import-alias`, and `ops-import` |
| `core/shared_rules/rust-items.md` | `type-impl-group`, `cfg-on-mod`, and `nested-crate` |
| `core/shared_rules/tests.md` | `test-location` and `test-mod-name-and-place` |
| `core/shared_rules/typescript-declarations.md` | The top-level constants, `const-name`, `function-form`, and `component-signature` |
| `core/shared_rules/typescript-style-rules.md` | The class and object forms, `image-bytes`, and `log-secret-param` |

## Project

The crate is `linter/project`.

| File | Scope |
|---|---|
| `project/ajax-files.md` | `ajax-name` and the ajax files below `util/ajax` |
| `project/ajax-tree-and-api-router.md` | `ajax-tree` and `router-folder`: the ajax tree and the API router |
| `project/comments.md` | `no-comment` and the comments that it permits |
| `project/components.md` | `no-lone-index`, `component-folder`, `jsx-prop-read`, and `layer-import` |
| `project/css-rules.md` | `nested-selector`, `single-root-selector`, `no-root-is-where`, `global-prefix`, `page-css`, `component-root-tag`, and `css-import` |
| `project/modules.md` | `module-shape` and `module-registration` |
| `project/pages.md` | `page-context` and `page-import` |
| `project/typescript-import-paths.md` | The import paths that `module-import` and `page-import` check |
