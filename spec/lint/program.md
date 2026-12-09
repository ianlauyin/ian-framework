# Program

The crate `ian-lint` has the `ian-lint` program and the exported lint function, report, and failure.

- `fe` checks only the frontend. `be` checks only Rust. No side argument checks both.
- The other argument is the root. The root is `.` when it is omitted. The arguments can be in either order.
- Two roots, or two sides, stops the run. A different argument that starts with `-` stops the run. `-h` or `--help` gives the usage.
- The modules `args`, `color`, `config`, `diagnostic`, `file`, `file_tree`, `lint`, and `rule` are public.
- After the errors, the report prints the reason of each rule that failed, one time for each rule.
