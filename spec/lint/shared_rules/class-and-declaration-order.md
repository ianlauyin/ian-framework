# Class and declaration order

The three rules are shared rules. They check only the files in `src`.

- `declaration-order`: A private `let` is in the same group as a constant. A statement that has no group, such as a call, a class, or an enum, is allowed at any place and does not change the order.
- `override-method-order`: The override methods are below the constructor and above the other methods. An override method has the `override` modifier. A method that is not an override can be before the constructor. In a class with no constructor, only an override method after a method that is not an override is an error.
- `private-method-last`: The private methods are below the other methods. A private method has the `private` modifier or a `#` name. The rule reports the first method after a private method that is not private, one time for each class.
- The two method rules check only a method, a getter, a setter, and a constructor. A property is not checked, also when it has `override` or its value is a function. A static method is checked the same as each other method. Each class is checked, also a class expression.
