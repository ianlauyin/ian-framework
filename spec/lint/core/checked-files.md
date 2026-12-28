# Checked files

- The linter reads one file tree for each side of the root (`program.md`). Each path that a rule gets is relative to the folder of the side, such as `src/module/user/index.ts`.
- The walk reads each file below the folder of the side. It obeys the ignore files, so the `.gitignore` of a project must name `node_modules` and `target`. It also reads a package below that folder, but a rule for the source code does not check it, because its paths do not start with `src`. Run the linter in that folder to check it.
- The file tree holds each file of the walk. A `.ts`, `.tsx`, or `.css` file is parsed. A `.rs` file is parsed only when it is in a `src` or a `tests` folder: `build.rs` is not checked. An image has only its size. Each other file has no data: it is in the tree so that a structure rule can see that the file is there.
- Trade-off: the walk parses each TypeScript and CSS file of the package, also a config file at the root and a `.d.ts` file. Most rules check only the files in `src`, so this costs parse time for files that no rule checks.
- A rule decides which paths it checks. A rule for the source code checks only a path that starts with `src`.
- A file that the linter cannot read or parse stops the run. The run prints only the first of these files, and no rule runs. The exit code is 2.
- A Rust file in a `tests` folder is checked the same as each other Rust file.
- Each Rust file can contain test items. A test item is an item at the top level or in an inline module with a `cfg` that names `test` or with an attribute that has the last segment `test`, `rstest`, or `test_case`. A `test` in `not(...)` is not a test. No Rust rule checks a test item, other than `no-comment`. `test-mod-name-and-place` checks only the name and the place of a test module.
- A TypeScript rule for the source code checks only a path that starts with `src`, so it does not check a test file.
