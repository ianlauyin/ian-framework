# CSS parser

- lightningcss gives the start of each rule that it knows. The byte scanner gives each span, each declaration, and each comment, and it parses each rule that lightningcss drops.
- A rule from lightningcss that is outside its block, or that overlaps the previous item, is not used. When lightningcss fails, the byte scanner parses the full file.
- A statement that starts with `@` is an at-rule. A statement that starts with `--` and has a block is a declaration.
- A statement ends after `;`, before `}`, or at the end of the file. An unclosed block ends at the end of the file.
- A stray `}` is skipped. A `{` or a `}` in parentheses or brackets does not open or close a block. A stray `)` or `]` does not change the depth.
- `/*` in a `url(...)` that has no quote does not start a comment.
- In a lightningcss location, a line number starts at 0, and a column starts at 1 and counts UTF-16 units. `\r\n`, `\r`, `\n`, and a form feed each end a line.
- A comma in parentheses, in brackets, in a string, or in a comment does not divide a selector list.
- A `.` in brackets, in a string, or in a comment does not start a class name. A `.` before a digit does not start a class name.
