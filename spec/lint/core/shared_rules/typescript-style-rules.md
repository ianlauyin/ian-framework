# TypeScript style rules

These rules are shared rules, and the project linter has `image-bytes` and `log-secret-param`. They check the files in `src`, but `image-bytes` checks each image of the frontend package.

- `function-in-object`: A top-level `const` object with a method or with a function value is an error. A group of functions is a class with `static` members.
- `single-method-class`: An exported class with only `static` members that has one public member, a method, is an error. The fix is an exported function.
- `all-static-class-private-helper`: In a file with an exported class with only `static` members, a top-level function or variable that only that class uses is an error. The fix is a `private static` member.
- `type-assertion`: `<Type>value` is an error. The form is `value as Type`.
- `image-import-name`: The default import of an image file (`png`, `jpg`, `jpeg`, `svg`, `webp`, `gif`) has a name in `PascalCase`.
- `no-import-meta-glob`: `import.meta.glob` is an error. It does not show which files it imports, and a missing file does not fail the build.
- `image-bytes` (project, image rule): An image is not larger than 200 KB. The exception is an image below a folder with the name `large-asset`, at any depth: it can have any size.
- `log-secret-param` (project, `fe_structure` rule): The log masks a value only by its key in an object, so a secret parameter of a `@Log` method goes to the log as plain text. The secrets are the RegExp literals of `maskPatterns` in `src/index.tsx`: an array, or the name of a top-level `const` with an array. The rule checks only each `context.ts` in `src/page`, because `@Log` is only for a `PageContext` class. A plain parameter of a `@Log` method with a name that one of the patterns matches is an error. A destructured parameter is not checked. A project with no `maskPatterns` is not checked. Trade-off: the Rust `regex` crate reads the patterns, and a pattern that it cannot read, such as one with a look-behind, is not used. An ignore comment does not stop the rule.
