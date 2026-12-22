# Source layout

`lint/` is a cargo workspace with four crates.

- `core` (`ian-lint-core`) has the core logic: the file data of each language, the file tree, the walk, the diagnostic, the ignore comment, the program of a linter, and the code that starts Biome and Stylelint. It also has the shared rules.
- `core/src/shared_rules` is the module of `core` that has the rules that the framework linters and the project linter run. A shared rule does not read the structure of a project, such as `module`, `page`, or `router/api`. It is not a crate of its own, because the ignore comment of `core` reads the id of `no-comment` from its rule.
- `linter/framework_fe`, `linter/framework_rs`, and `linter/project` are the three linters (`linters-and-rule-lists.md`). `linter/project` also has the rules that read the structure of a project.
- A linter is a library with a `main.rs`. The library has `RULES` and `check`. `main.rs` only calls `ian_lint_core::main(check)`.
- The rules are in groups by the data that they read: `asset`, `css`, `rs`, `ts`, `folder`, and `cross` (only in `linter/project`). Each group has one module file with the module declarations. There is no rule struct and no file that lists all the rules of the workspace.
- Each rule file has a `diagnose` function and a `RULE` with the rule id and the reason. The reason tells why the rule exists. The types of `diagnose` are in `core/src/lint/rule.rs`: a file rule gets the path and the file data, an asset rule gets the path and the size, and a folder rule gets the file tree.
- A rule examines the path first: each path is relative to the root, so a rule for the source code returns for a path that does not start with `src`.
- A shared rule that has a setting of a project has `diagnose` and `diagnose_with`. The project linter has a rule file with the same name that calls `diagnose_with` with its setting: `function-form`. `file-name` of the project linter calls the shared rule for each file that has no project name rule. `env-name` and `std-env` have `diagnose` and `diagnose_framework`.
- A rule builds each diagnostic with `Diagnostic::ian_lint` and the line and the column. There is no report helper.
- A folder rule loops over the tree itself, and it reads the parsed files of the tree. The tree holds each file of the package, so a folder rule filters by the extension or by the `File` variant.
- A cross rule checks the frontend package against the backend crate. It gets one tree with the files of the two sides and the two src folders.
- Only `core` uses the walk crate. `core/src/file` parses each file. A TypeScript rule reads the oxc syntax tree and the semantic data of `TsFile`. A Rust rule reads the syntax tree of `syn`. A CSS rule reads the selector list.
- `TsFile` has helpers for the data that many rules read: the top-level declarations, functions, and constants, the imports, the exported classes with only `static` members, the exported components, the text and the position of a node. A rule that needs more has its own private function. There is no generic node layer.
- The rule code does not index a slice and does not use a `_` arm for an enum, because the clippy list of the workspace does not permit them.
- `linter/project/src/cross/ajax_pair.rs` is not a rule. It gives each service file with its handler file to the rules `ajax-handler`, `ajax-path`, and `ajax-type`.
- A rule id can have a file rule and a folder rule: `component-folder`, `module-shape`, and `json-camel-case`.
- The tests of a rule that came from the newer linter are in `tests/<group>/<rule>.rs` of its crate, with the helpers in `tests/<group>/support.rs`. The tests of each other rule are in `#[cfg(test)] mod tests` at the end of the rule file, with the helpers in the `tests` module of the group module file. The tests of the other code of `core` are in the source files.
