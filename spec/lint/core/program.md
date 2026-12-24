# Program

Each linter (`../linters-and-rule-lists.md`) is a program with the same arguments and the same output. The code is `run` in `core/src/run.rs`.

- The only argument is the root. The root is the current folder when it is omitted. One run checks the frontend and the backend of the root.
- Each linter gives `run` a `LintConfig`: `fe` is the folder of the frontend package and `be` is the folder of the backend crate, relative to the root. The path `.` is the root. A side that is `None`, or that has no folder in the root, is not checked. A root with no side is a failure, so a wrong root does not pass.
- Each diagnostic shows the linter before the rule id: `ian-lint/<rule>`, `biome/<rule>`, or `stylelint/<rule>`. A diagnostic of `ian-lint` has a `fix` line. The three linter programs print `ian-lint` for their own rules.
- The path of a diagnostic is relative to the root, such as `frontend/src/index.tsx`, or `./src/index.tsx` when the side is the root. A path in the text of a diagnostic can be relative to the folder of the side.
- After the errors, the report prints the reason of each `ian-lint` rule that failed, one time for each rule.
- The output is text, not JSON: its reader is an AI agent, and text costs fewer tokens. The output has colour only on a terminal.
- The exit code is 0 for no errors and 1 for lint errors. It is 2 when Biome or Stylelint did not run correctly, when the linter cannot read or parse a file, or when the root has no side. The run stops at the first of these failures and prints only that failure.
- The build settings pin each oxc crate to one exact version, because the API of oxc changes between versions.
