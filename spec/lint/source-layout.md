# Source layout

- Each rule group (`css`, `ts`, `rs`, `folder`) has one module file that holds the module declarations, the `Diagnose` function type, and the rule lists of each ruleset. There is no rule struct and no file that lists all the rules.
- Each rule file has a `diagnose` function. A file rule gets the path, the file data, and the src folders of its side. A folder rule gets the file tree and the src folders.
- A rule examines the path first: a rule that does not check a test file returns for a path in `tests`.
- A rule builds each diagnostic with `Diagnostic::new` and the line and the column. There is no report helper.
- The rules that check one file and the rules that need the file tree are in different folders. A folder rule loops over the tree itself, and it reads and parses the files that it needs. CSS has no folder rule.
- The file data of each language is in the `file` module. There is no `support` folder. The file data has no path and no src folders. `file/place.rs` has the path helpers.
- `lint.rs` loads the configuration, walks the tree, runs the folder rules, and calls `rule/check.rs` for each file of the selected side.
- `rule/check.rs` reads one file, parses it, runs the rules of its language, and applies the ignore comments.
- Each rule file has a `RULE` with the rule id and the reason. The reason tells why the rule exists.
- Only the `file` module and `file_tree.rs` use a parser crate or the walk crate. A CSS rule, a TypeScript rule, and a folder rule read only the file data. A Rust rule reads the syntax tree of `syn`.
- A TypeScript file gives a flat list of nodes with parents, in the order of the source. Each node has a line, a column, and a kind that holds only the data that a rule reads. When a rule needs more data, add it to the kind.
- The TypeScript file data has no tree helper: a rule that needs the children or the ancestors of a node has its own private function. This duplication is accepted.
- A CSS file gives its source and its items: the comments, the declarations, the rules, and the at-rules. An item has byte offsets, and the file gives the line and the column of an offset.
- A Rust file gives the syntax tree. `file/rs.rs` gives the line and the column of a span.
- A test is in `check`, `css`, `folder`, `rs`, or `ts`.
