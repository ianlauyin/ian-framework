# Components

`component-folder` is a TypeScript rule and a folder rule with the same name. Only the `project` ruleset runs it.

- A component folder is a folder directly in `component` in the src folder. Each component folder has an `index.tsx`. A folder deeper in a component folder is not checked by the folder rule.
- A file directly in `component` is an error of the folder rule.
- The TypeScript rule checks each `index.tsx` below `component`. The export is a function declaration or a constant with the name of the folder of the file.
- The props type is the type of the first parameter. A first parameter with a type has the type `Props`, also with type arguments. An inline type, a qualified name, and each other type are errors. A first parameter with no type and a component with no parameter are not checked.
- A `Props` in the file is an exported interface before the component. A `Props` that the file imports is not checked.
- The TypeScript rule also checks the name of the export of each `.tsx` file below `page`. A file that is not `index.tsx` exports its file name. An `index.tsx` in a folder that is not `Main` and is not a page exports the name of that folder. An `index.tsx` in `Main` or directly in a page exports the name of the page in `PascalCase`. For the root page, that name is `Main`.
- The props type of a component of a page is not checked.
- `component-props`: Only the `project` ruleset runs it. It checks each `.tsx` file in the src folder. A component is a function declaration at the top level with a name in `PascalCase`, also when it is not exported.
- `component-props`: A first parameter of a component has the name `props`, so a destructured parameter is an error. A component has the return type `JSX.Element`. A second exported function declaration in the file is an error, also when it is not a component.
- `layer-import`: Only the `project` ruleset runs it. A file in `component` does not import from `page` or `module`. A file in `util` or `i18n` does not import from `component`, `page`, or `module`. A file in `module` does not import from `component` or `page`. A type import is also an error. A test file is not checked.
- `layer-import`: A file in `component` that imports `moduleState` from `ian-framework-fe` is an error.
