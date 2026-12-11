# Source layout

- Each rule group (`css`, `ts`, `rs`, `folder`) has one module file that holds the module declarations, the `Diagnose` function type, and the rule lists of each ruleset. There is no rule struct and no file that lists all the rules.
- Each rule file has a `diagnose` function. A file rule gets the path, the file data, and the src folders of its side. A folder rule gets the file tree and the src folders.
- A rule examines the path first: a rule that does not check a test file returns for a path in `tests`.
- A rule builds each diagnostic with `Diagnostic::ian_lint` and the line and the column. There is no report helper.
- The rules that check one file and the rules that need the file tree are in different folders. A folder rule loops over the tree itself, and it reads the parsed files of the tree. CSS has no folder rule.
- The file data of each language is in the `file` module. There is no `support` folder. The file data has no path and no src folders. `file/place.rs` has the path helpers.
- `file.rs` has the `File` enum: a parsed CSS, Rust, or TypeScript file with its source. `file_tree.rs` walks the root and holds each parsed file.
- `lint.rs` loads the configuration, walks the tree, starts Biome and Stylelint, runs the folder rules, and calls `rule/check.rs` for each file of the selected side.
- `rule/check.rs` runs the rules of the language of one parsed file, and applies the ignore comments.
- `tool.rs` and the `tool` folder start Biome and Stylelint and read their output.
- Each rule file has a `RULE` with the rule id and the reason. The reason tells why the rule exists.
- Only the `file` module and `file_tree.rs` use a parser crate or the walk crate. A CSS rule, a TypeScript rule, and a folder rule read only the file data. A Rust rule reads the syntax tree of `syn`.
- A TypeScript file gives a flat list of nodes with parents, in the order of the source. Each node has a line, a column, and a kind that holds only the data that a rule reads. When a rule needs more data, add it to the kind. The kind owns its text, because the file tree holds the parsed file. Trade-off: this needs more allocations than text that borrows from the source.
- The TypeScript file data has no tree helper: a rule that needs the children or the ancestors of a node has its own private function. This duplication is accepted. `TsFile::kind` gives the kind of a node index.
- The rule code does not index a slice and does not use a `_` arm for an enum, because the clippy list of the crate does not permit them.
- A CSS file gives a flat list of its selectors. Each selector has its line and its column.
- A Rust file gives the syntax tree. `file/rs.rs` gives the line and the column of a span.
- A test is in `css`, `folder`, `framework`, `rs`, or `ts`. The helpers of a test folder are in its `support.rs`.
