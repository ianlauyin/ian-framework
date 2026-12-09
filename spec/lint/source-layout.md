# Source layout

- Each language has one module file that holds the module declarations and the rule type. Each other module file of a folder holds only module declarations.
- The rules that check one file and the rules that check one folder are in different folders. CSS has no folder rule.
- The file data of each language is in the `file` module. There is no `support` folder.
- `rule/check.rs` reads one file, parses it, runs the rules of its language, and applies the ignore comments.
- Each rule file has a `RULE` with the rule id and the reason. The reason tells why the rule exists.
- Only the `file` module and `file_tree.rs` use a parser crate or the walk crate. A CSS rule, a TypeScript rule, and a folder rule read only the file data. A Rust rule reads the syntax tree of `syn`.
- A TypeScript file gives a flat list of nodes with parents, in the order of the source. Each node has a kind that holds only the data that a rule reads. When a rule needs more data, add it to the kind.
- A CSS file gives its items: the comments, the declarations, the rules, and the at-rules.
- A test is in `check`, `css`, `folder`, `rs`, or `ts`.
