# Program

The crate `ian-lint` has the `ian-lint` program and the exported check, report, and failure.

- `fe` checks only the frontend. `be` checks only Rust. No side argument checks both.
- The other argument is the root. The root is `.` when it is omitted. The arguments can be in either order.
- Two roots, or two sides, stops the run. A different argument that starts with `-` stops the run. `-h` or `--help` gives the usage.
- The modules `args`, `config`, `file`, `files`, and `rule` are public.
