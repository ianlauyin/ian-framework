# TypeScript declarations

- A constant is a `const` at the top level with a value, also when it is exported. A `declare const` is not a constant.
- `function-form` (shared): It checks the files in `src`. A `const` at the top level with an arrow function or a function expression as its value is an error: all top-level functions have the form `function name() {}`. An arrow function in a function, a class, a call, or an object is not an error.
- `function-form`: The case of a function name tells its kind. A component has the return type `JSX.Element` and a name in `PascalCase`. A function in a folder with the name `decorator` is a decorator and has a name in `PascalCase`. Each other function has a name in `camelCase`. In a `.tsx` file, a function with no return type can be a component, so its case is not checked.
- `function-form` in the project linter permits the constants `initialState` and `initialStore` as arrow functions, because `declaration-order` then keeps them above the page class and the module class.
