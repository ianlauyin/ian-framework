# Biome and Stylelint

- A linter runs its own rules, Biome and Stylelint together, and prints one list of errors. Biome and Stylelint run as child processes, at the same time as its own rules.
- The two tools run only when the root has a frontend package. They run in the folder of that package, so a run on a project needs its `node_modules`.
- Each tool is the program in `node_modules/.bin` of the package or of a folder above it. A tool that does not start is a failure.
- Biome runs `check` with the formatter off, and it reads the `biome.json` of the project. Each item of its output is an error, also a warning or an info.
- Stylelint checks `src/**/*.css` of the package with the Stylelint configuration of the project. Each item of its output is an error.
- Stylelint starts slowly, so it runs only when the package has a `.css` file below `src`.
- A tool with an output that the linter cannot read is a failure, and the run prints its raw output. A failure is not a lint error: the exit code is 2. The run stops at the first failure and does not wait for the other tool.
- A diagnostic of a tool has no `fix` line and no reason. An `ian-lint-ignore` comment does not stop it: use the ignore comment of the tool.
- `framework_fe` has a Stylelint configuration that extends `stylelint-config-standard`. It also sets the rules of Stylelint that the standard configuration does not set, and it reports each disable comment that is not necessary, has no scope, or has no description. A project copies this configuration.
- The configuration does not set these rules:
  - The `*-list` and `*-pattern` rules. They need project data.
  - `max-nesting-depth`, the `selector-max-*` rules, `selector-no-qualifying-type` and `no-descending-specificity`. The CSS rules of `ian-lint` decide the selector structure.
  - The `*-layout-mappings` rules and `color-no-hex`.
- `relative-selector-nesting-notation` is `implicit`: `& > .a` is an error of Stylelint, not of `ian-lint`. `& .a` and `& div` are errors of Stylelint and of `nested-selector`.
