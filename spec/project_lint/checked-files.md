# Checked files

- The linter checks the files in `src` and in `tests` of each package. It does not check the other files in a package.
- The walk skips each `node_modules` folder, also when no ignore file names it.
- The file tree holds only the files that a rule reads: the `.ts`, `.tsx` and `.css` files of the frontend packages, without `.d.ts`, and the `.rs` files of the Rust packages. The walk reads and parses each of these files one time, for each side argument, because a rule for the two sides reads the two sides.
- Each path is relative to the root. A folder is a folder that has a file of the tree below it, so a folder rule does not see an empty folder or a folder with only other files.
- A diagnostic shows the path with the root before it. With the root `.`, it shows the path relative to the root.
- A file that the linter cannot read or parse stops the run. The run prints only the first of these files, and no rule runs. The exit code is 2.
- A folder rule checks only the folders and the files in `src`. A folder rule for the two sides runs with each side argument and gets the src folders of the frontend and of Rust.
