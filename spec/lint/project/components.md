# Components

`component-folder` is a TypeScript rule and a folder rule with the same name.

- A component folder is a folder directly in `component` in the src folder. Each component folder has an `index.tsx`. A folder deeper in a component folder is not checked by the folder rule.
- A file directly in `component` is an error of the folder rule.
- The TypeScript rule checks each `index.tsx` below `component`. The export is a function declaration or a constant with the name of the folder of the file.
- The props type is the type of the first parameter. A first parameter with a type has the type `Props`, also with type arguments. An inline type, a qualified name, and each other type are errors. A first parameter with no type and a component with no parameter are not checked.
- A `Props` in the file is an exported interface before the component. A `Props` that the file imports is not checked.
- The TypeScript rule also checks the name of the export of each `.tsx` file below `page`. A file that is not `index.tsx` exports its file name. An `index.tsx` in a folder that is not `Main` and is not a page exports the name of that folder. An `index.tsx` in `Main` or directly in a page exports the name of the page in `PascalCase`. For the root page, that name is `Main`.
- The props type of a component of a page is not checked.
- `component-signature`: It checks each `.tsx` file in `src`. Each top-level function declares its return type, so that `JSX.Element` tells a component. `JSXElement`, the alias of Solid, is an error. The first parameter of a component has the name `props`, so a destructured parameter is an error. The rule does not check the name of the props type: `component-folder` checks it for a file in `component`.
- `jsx-prop-read`: It checks each `.tsx` file in `src`. In Solid, a JSX prop is a getter, and each read makes its elements again. A JSX prop is a member with the type `JSX.Element` in the type of the first parameter of a top-level function: an inline type, or an interface of the same file. When a condition (`when` of `<Show>` or `<Match>`, `a ? b : c`, `a && b`) reads a JSX prop and its body reads it again, the rule reports the second read.
- `layer-import`: A file in `component` does not import from `page` or `module`. A file in `util` or `i18n` does not import from `component`, `page`, or `module`. A file in `module` does not import from `component` or `page`. A type import is also an error. A test file is not checked.
- `layer-import`: A file in `component` that imports `moduleState` from `ian-framework-fe` is an error.
