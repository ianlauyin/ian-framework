# Checked files

- The root is the package folder or the crate folder. Each path that a rule gets is relative to the root, such as `src/module/user/index.ts`.
- The walk reads each file below the root. It obeys the ignore files, so the `.gitignore` of a project must name `node_modules` and `target`. It also reads a package below the root, such as `framework_rs/macros`, but a rule for the source code does not check it, because its paths do not start with `src`. Run the linter in that folder to check it.
- The file tree holds each file of the walk. A `.ts`, `.tsx`, or `.css` file is parsed. A `.rs` file is parsed only when it is in a `src` or a `tests` folder: `build.rs` is not checked. An image has only its size. Each other file has no data: it is in the tree so that an `fe` rule can see that the file is there.
- Trade-off: the walk parses each TypeScript and CSS file of the package, also a config file at the root and a `.d.ts` file. Most rules check only the files in `src`, so this costs parse time for files that no rule checks.
- A rule decides which paths it checks. A rule for the source code checks only a path that starts with `src`.
- A file that the linter cannot read or parse stops the run. The run prints only the first of these files, and no rule runs. The exit code is 2.
- For the cross rules, `cross::diagnose` of the project linter makes a second tree with the files of the two sides. The paths of the other side start with `..`. The file rules and the other `fe` rules do not get this tree. The second tree shares the parsed files of the first tree.
