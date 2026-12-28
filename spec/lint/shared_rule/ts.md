# Shared TypeScript rules

These rules check only the files in `src`.

## `all-static-class-private-helper`

- In a file with an exported class with only `static` members, a top-level function or variable that only that class uses is an error. The fix is a `private static` member.

## `class-method-order`

- The methods of a class have this order: the constructor, the override methods, the other methods, the private methods.
- An override method has the `override` modifier. A private method has the `private` modifier or a `#` name. A private constructor is a constructor, and a private override method is an override method.
- The rule reports only the first method that is not in the order, one time for each class.
- The rule checks only a method, a getter, a setter, and a constructor. A property is not checked, also when it has `override` or its value is a function. A static method is checked the same as each other method. Each class is checked, also a class expression.

## `component-signature`

- It checks each `.tsx` file in `src`. Each top-level function declares its return type, so that `JSX.Element` tells a component. `JSXElement`, the alias of Solid, is an error. The first parameter of a component has the name `props`, so a destructured parameter is an error. The rule does not check the name of the props type: in a project, `component-props` checks it for a file in `component`.

## `function-in-object`

- A top-level `const` object with a method or with a function value is an error. A function value in parentheses or in a type cast is also a function value. A group of functions is a class with `static` members.

## `image-import-name`

- The default import of an image file (`png`, `jpg`, `jpeg`, `svg`, `webp`, `gif`) has a name in `PascalCase`.

## `no-assigned-function`

- It checks the files in `src`. A `const` at the top level with an arrow function or a function expression as its value is an error: all top-level functions have the form `function name() {}`. A function in parentheses or in a type cast, such as `(() => {}) as Handler` or `(() => {}) satisfies Handler`, is also an error. The reason: the rules for functions and components read only function declarations, so they do not find a function in a `const`. An arrow function in a function, a call, or an object is not an error.
- A class property that is an arrow function is an error in each class in `src`, also in a nested class and a class expression. A function expression is not an error. The reason: an arrow function property is not on the prototype, so a subclass cannot override it and call `super`.

## `no-import-meta-glob`

- `import.meta.glob` is an error. It does not show which files it imports, and a missing file does not fail the build.

## `single-method-class`

- An exported class with only `static` members that has one public member, a method, is an error. The fix is an exported function.

## `type-assertion`

- `<Type>value` is an error. The form is `value as Type`.
