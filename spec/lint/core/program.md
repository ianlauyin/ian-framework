# Program

Each linter (`../linters-and-rule-lists.md`) is a program with the same arguments and the same output. The code is `main` in `core/src/lint.rs`.

- The only argument is the root: a package folder or a crate folder. The root is the current folder when it is omitted. A linter always runs for one package or one crate.
- Each diagnostic shows the linter before the rule id: `ian-lint/<rule>`, `biome/<rule>`, or `stylelint/<rule>`. A diagnostic of `ian-lint` has a `fix` line. The three linter programs print `ian-lint` for their own rules.
- The path of a diagnostic is relative to the root.
- After the errors, the report prints the reason of each `ian-lint` rule that failed, one time for each rule.
- The output is text, not JSON: its reader is an AI agent, and text costs fewer tokens. The output has colour only on a terminal.
- The exit code is 0 for no errors and 1 for lint errors. It is 2 when Biome or Stylelint did not run correctly, or when the linter cannot read or parse a file. The run stops at the first of these failures and prints only that failure.
- The build settings pin each oxc crate to one exact version, because the API of oxc changes between versions.
