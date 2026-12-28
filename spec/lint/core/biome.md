# Biome

- A linter runs its own rules and Biome together, and prints one list of errors. Biome runs as a child process, at the same time as its own rules.
- Biome runs only when the root has a frontend package. It runs in the folder of that package, so a run on a project needs its `node_modules`.
- The program is `biome` in `node_modules/.bin` of the package or of a folder above it. If it does not start, that is a failure.
- Biome runs `check` with the formatter off, and it reads the `biome.json` of the project. It checks the TypeScript files and the CSS files. Each item of its output is an error, also a warning or an info.
- An output that the linter cannot read is a failure, and the run prints the raw output. A failure is not a lint error: the exit code is 2.
- A diagnostic of Biome has no `fix` line and no reason. An `ian-lint-ignore` comment does not stop it: use `biome-ignore`.
- `framework_fe` has a Biome configuration. A project copies this configuration.
- The configuration does not set these CSS rules:
  - `noDuplicateProperties`. It reports a fallback, such as `height: 100vh` before `height: 100dvh`, and it has no option to permit it.
  - `noZeroLengthUnit`. It reports `0px` in a custom property, but `calc()` needs the unit there. It has no option to permit it.
  - `noUnknownAtRuleDescriptor`. Biome 2.6.9 does not have it.
  - `noUndeclaredCustomProperties`. It is slow: with it, `biome check` of `merit-project` takes 18 s, and 0.23 s without it. `no-undeclared-custom-property` of `ian-lint` does this check.
  - `noDescendingSpecificity`, `noExcessiveSelectorClasses` and `noExcessiveSelectorComplexity`. The CSS rules of `ian-lint` decide the selector structure.
- `noShortTimeValues` has `minimum: 100`. The rule does nothing without this option.
- Trade-off: Biome has no rule for these checks: an animation that is not declared, a named color, and the empty line before a rule. For the notation of a color, it checks only the lightness.
