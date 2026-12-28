# Program

Each linter (`../linters-and-rule-lists.md`) is a program with the same output. The code is `run` in `core/src/run.rs`.

- The program has no argument. The root is the current folder, so go to the root before the run. One run checks the frontend and the backend of the root.
- Each linter gives `run` its rules and a `LintConfig`: `fe` is the folder of the frontend package and `be` is the folder of the backend crate, relative to the root. The path `.` is the root. A side that is `None`, or that has no folder in the root, is not checked. A root with no side is a failure, so a wrong root does not pass.
- `ian-lint` reads the two folders from `lint.config.json` in the root, such as `{"fe": "web", "be": "."}`. A key that is omitted, or a root with no file, gives `frontend` and `backend`. Thus a project that is only one crate at its root has `{"be": "."}`. A file that is not JSON, or a key that is not a string, is a failure with the exit code 2. The code is in the `main.rs` of `linter/project`. The two framework linters do not read the file.
- Each diagnostic shows the linter before the rule id: `ian-lint/<rule>` or `biome/<rule>`. A diagnostic of `ian-lint` has a `fix` line. The three linter programs print `ian-lint` for their own rules.
- The path of a diagnostic is relative to the root, such as `frontend/src/index.tsx`, or `./src/index.tsx` when the side is the root. A path in the text of a diagnostic can be relative to the folder of the side.
- After the errors, the report prints the reason of each `ian-lint` rule that failed, one time for each rule.
- The output is text, not JSON: its reader is an AI agent, and text costs fewer tokens. The output has colour only on a terminal.
- The exit code is 0 for no errors and 1 for lint errors. It is 2 when Biome did not run correctly, when the linter cannot read or parse a file, or when the root has no side. The run stops at the first of these failures and prints only that failure.
- The build settings pin each oxc crate to one exact version, because the API of oxc changes between versions.
