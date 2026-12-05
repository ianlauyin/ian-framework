# Rust macro calls

- The arguments of a macro call are read as expressions with commas between them. When that fails, they are read as statements. When the two fail, the code in the macro call is not checked.
- The rules `config-import`, `env-name`, `exception-code`, `exception-new`, `no-panic`, `ops-import`, `std-env`, `super-path`, and `test-crate-path` check the code in a macro call.
