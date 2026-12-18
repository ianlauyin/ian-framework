# CLI and exit status

The crate `ian-project-lint` has the `ian-project-lint` program and the exported lint function, report, and failure.

- `frontend` checks only the frontend. `backend` checks only Rust. No side argument checks both.
- The other argument is the root. The root is `.` when it is omitted. The arguments can be in either order.
- After `--`, the next argument is a root path, not a scope or an option. Use `ian-project-lint -- frontend` to check both sides in a folder named `frontend`.
- Two roots, or two sides, stops the run. A different argument that starts with `-` stops the run. `-h` or `--help` gives the usage.
- The modules `args`, `color`, `config`, `diagnostic`, `external_linter`, `file`, `file_tree`, `rule`, and `runner` are public.
- Each diagnostic shows the linter before the rule id: `ian-project-lint/<rule>`, `biome/<rule>`, or `stylelint/<rule>`. A diagnostic of `ian-project-lint` has a `fix` line.
- After the errors, the report prints the reason of each `ian-project-lint` rule that failed, one time for each rule.
- The output is text, not JSON: its reader is an AI agent, and text costs fewer tokens. The output has colour only on a terminal.
- The exit code is 0 for no errors and 1 for lint errors. It is 2 when a linter did not run correctly, when the configuration is not correct, or when the linter cannot read or parse a file.
- The build settings pin each oxc crate to one exact version, because the API of oxc changes between versions.
