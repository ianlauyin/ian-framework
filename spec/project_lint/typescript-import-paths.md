# TypeScript import paths

These decisions apply to `state-module-import-scope` and `no-sibling-page-import`.

- An alias path and a relative path are each checked. A relative path that goes out of the src folder is not checked.
- An `import`, a re-export with `from`, and an `import()` with a string literal are each checked.
