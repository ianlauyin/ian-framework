# Source layout

- Each language has one module file that holds the module declarations and the rule type. Each other module file of a folder holds only module declarations.
- The rules that check one file and the rules that check one folder are in different folders. CSS has no folder rule.
- The file data of each language is in the `file` module. There is no `support` folder.
- A test is in `check`, `css`, `folder`, `rs`, or `ts`.
