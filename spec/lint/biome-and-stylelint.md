# Biome and Stylelint

- `ian-lint` runs its own rules, Biome and Stylelint together, and prints one list of errors. Biome and Stylelint run as child processes, at the same time as the rules of `ian-lint`.
- The two tools run only when the side argument checks the frontend. They run one time in each frontend package folder of `lint.config.json`.
- Each tool is the program in `node_modules/.bin` of the package folder or of a folder above it. A tool that does not start is a failure.
- Biome runs `check` with the formatter off, and it reads the `biome.json` of the project. Each item of its output is an error, also a warning or an info.
- Stylelint checks `src/**/*.css` of the package with the Stylelint configuration of the project. Each item of its output is an error.
- A frontend package with no Stylelint configuration file (`stylelint.config.*` or `.stylelintrc*`) in its folder or in a folder above it is a failure, also when the package has no CSS file.
- Stylelint starts slowly, so it runs only when the package has a `.css` file below `src`.
- A tool that exits with an error and gives no diagnostic is a failure, and the report prints its raw output. A failure is not a lint error: the exit code is 2.
- A diagnostic of a tool has no `fix` line and no reason. An `ian-lint-ignore` comment does not stop it: use the ignore comment of the tool.
- `framework_fe` has a Stylelint configuration that extends `stylelint-config-standard`.
