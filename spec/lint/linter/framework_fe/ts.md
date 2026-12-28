# TypeScript rules of `ian-lint-framework-fe`

The project linter has the same two rules with its own exceptions (`../project/ts.md`).

## `file-name`

- It checks the files in `src`. The name of a file is the text before its first `.`. A file that exports only one class or one function has the name of that export. A file that exports only one component has the name of the component. A component is a function with the return type `JSX.Element`. Each other file has a name in `kebab-case`. An export of a type is not counted.
- An `index` file is the same as each other file.

## `top-level-name-case`

- A constant is a `const` at the top level with a value, also when it is exported. A `declare const` is not a constant.
- It checks the files in `src`. The name of a constant is `ALL_UPPER`. The name of a `const` function is not checked: `no-assigned-function` reports it.
- The case of a function name tells its kind. A component has the return type `JSX.Element` and a name in `PascalCase`. Each other function has a name in `camelCase`. The rule reads only `JSX.Element`, because `component-signature` reports an absent return type and `JSXElement`.
- A function that is not a component in a folder with the name `decorator` is a decorator and has a name in `PascalCase`.
