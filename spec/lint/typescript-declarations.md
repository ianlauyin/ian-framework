# TypeScript declarations

- Only an `import` at the top level with braces is read.
- A constant is a `const` at the top level, also when it is exported.
- A `function` declaration at the top level is also read as a constant, also when it is exported. Its type is the return type of the function. The type of each other constant is its type annotation. Only a plain type name is a type.
- `no-top-level-arrow`: The two rulesets run this rule, and a test file is also checked. A `const`, `let`, or `var` at the top level with an arrow function as its value is an error, also when it is exported or has a type annotation. `export default` with an arrow function is an error. An arrow function in a function, a class, a call, or an object is not an error. A function expression is not an error.
