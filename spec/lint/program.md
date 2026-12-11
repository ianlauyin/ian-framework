# Program

The crate `ian-lint` has the `ian-lint` program and the exported lint function, report, and failure.

- `fe` checks only the frontend. `be` checks only Rust. No side argument checks both.
- The other argument is the root. The root is `.` when it is omitted. The arguments can be in either order.
- Two roots, or two sides, stops the run. A different argument that starts with `-` stops the run. `-h` or `--help` gives the usage.
- The modules `args`, `color`, `config`, `diagnostic`, `file`, `file_tree`, `lint`, `rule`, and `tool` are public.
- Each diagnostic shows the linter before the rule id: `ian-lint/<rule>`, `biome/<rule>`, or `stylelint/<rule>`. A diagnostic of `ian-lint` has a `fix` line.
- After the errors, the report prints the reason of each `ian-lint` rule that failed, one time for each rule.
- The output is text, not JSON: its reader is an AI agent, and text costs fewer tokens. The output has colour only on a terminal.
- The exit code is 0 for no errors and 1 for lint errors. It is 2 when a linter did not run correctly, when the configuration is not correct, or when the linter cannot read or parse a file.
- The build settings pin each oxc crate to one exact version, because the API of oxc changes between versions.
