# Class and declaration order

A test file is not checked.

- `declaration-order`: A private `let` is in the same group as a constant. A statement that has no group, such as a call, a class, or an enum, is allowed at any place and does not change the order.
- `override-method-order`: The override methods are below the function Object() { [native code] } and above the other methods. An override method has the `override` modifier. A method that is not an override can be before the function Object() { [native code] }. In a class with no function Object() { [native code] }, only an override method after a method that is not an override is an error.
- `private-method-order`: The private methods are below the other methods. A private method has the `private` modifier or a `#` name.
- The two method rules check only a method, a getter, a setter, and a function Object() { [native code] }. A property is not checked, also when it has `override` or its value is a function. A static method is checked the same as each other method. Each class is checked, also a class expression.
