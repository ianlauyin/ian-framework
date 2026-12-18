# Rust macro calls

- The arguments of a macro call are read as expressions with commas between them. When that fails, they are read as statements. When the two fail, the code in the macro call is not checked.
- The rules `app-config-read-location`, `framework-environment-access`, `error-code-constant`, `no-panic-prone-operations`, `ops-module-import-scope`, and `no-direct-std-env-read` check the code in a macro call.
