# Components

`component-folder` is a TypeScript rule and a folder rule with the same name. Only the `project` ruleset runs it.

- A component folder is a folder directly in `component` in the src folder. Each component folder has an `index.tsx`. A folder deeper in a component folder is not checked by the folder rule.
- The TypeScript rule checks each `index.tsx` below `component`. The export is a function declaration or a constant with the name of the folder of the file.
- The props type is the type of the first parameter. A first parameter with a type has the type `Props`, also with type arguments. An inline type, a qualified name, and each other type are errors. A first parameter with no type and a component with no parameter are not checked.
- A `Props` in the file is an exported interface before the component. A `Props` that the file imports is not checked.
