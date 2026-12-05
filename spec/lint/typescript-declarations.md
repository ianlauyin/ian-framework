# TypeScript declarations

- Only an `import` at the top level with braces is read.
- A constant is a `const` at the top level, also when it is exported.
- The type of a constant that is an arrow function is the return type of the function. The type of each other constant is its type annotation. Only a plain type name is a type.
