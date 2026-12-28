# Shared frontend structure rules

## `nested-package`

- A `package.json` in a folder below the root is an error, because a package must not be inside a package. Put the package in a folder next to the other package. The walk obeys the ignore files, so a `package.json` in `node_modules` is not checked. The rule for a crate is `nested-crate` (`rs_structure.md`).

## `test-location`

- A TypeScript test file has `.test.` or `.spec.` in its name. It is in the `test` folder next to `src`, and its folder path in `test` is a folder path that exists in `src`: the test of `src/util/format.ts` is `test/util/format.test.ts`.
