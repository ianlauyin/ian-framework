# Class method order

`class-method-order` is a shared rule. It checks only the files in `src`.

- The methods of a class have this order: the constructor, the override methods, the other methods, the private methods.
- An override method has the `override` modifier. A private method has the `private` modifier or a `#` name. A private constructor is a constructor, and a private override method is an override method.
- The rule reports only the first method that is not in the order, one time for each class.
- The rule checks only a method, a getter, a setter, and a constructor. A property is not checked, also when it has `override` or its value is a function. A static method is checked the same as each other method. Each class is checked, also a class expression.
