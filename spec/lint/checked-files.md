# Checked files

- The linter checks the files in `src` and in `tests` of each package. It does not check the other files in a package.
- The walk skips each `node_modules` folder, also when no ignore file names it.
- The file tree holds only files. Each path is relative to the root. A folder is a folder that has a file below it, so a folder rule does not see an empty folder.
- A diagnostic shows the path with the root before it. With the root `.`, it shows the path relative to the root.
- A file that the linter cannot read is a failure. A TypeScript or Rust file that does not parse is a failure, and the rules do not check that file. A run has one failure for all these files, with one line for each file.
- A folder rule checks only the folders and the files in `src`. A folder rule for the two sides runs with each side argument and gets the src folders of the frontend and of Rust.
