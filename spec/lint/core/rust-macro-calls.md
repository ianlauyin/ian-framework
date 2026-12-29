# Rust macro calls

- The arguments of a macro call are read as expressions with commas between them. When that fails, they are read as statements. When the two fail, the code in the macro call is not checked.
- `core/src/file/rs/node.rs` reads the arguments of each macro call one time, and the nodes of the arguments are in the node list of the file (`../source-layout.md`). Thus each rule that reads the node list checks the code in a macro call: `cfg-on-mod`, `config-access`, `env-access`, `exception-code`, `job-folder`, `no-import-alias`, `no-panic`, and `ops-import`. `ajax-backend-sync` reads the routes in a macro call. `exception-message` reads the nodes of each function, and these also have the code in a macro call.
- A rule that reads only the item lists does not check an item in a macro call: `type-impl-group`, `import-group-order`, and `result-type`. An inline module in a macro call is an item list, so these rules check it.
