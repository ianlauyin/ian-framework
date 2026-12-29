# Spec

A spec file holds only the key design decisions, the behaviour, and the requirements. Read the code for the implementation details. When you change the code or the design, update the spec in the same change.

Put a rule in one file only. When a rule applies to more than one feature, put it in the shared file and refer to that file.

| File | Scope |
|---|---|
| `framework_fe/catalog.md` | Frontend framework: ajax, file upload and download, browser logger, module, page, router, locale and theme, utilities, version check |
| `framework_rs/catalog.md` | Backend framework: server, routes, config, DB, Redis, logging, sessions, request checks, Google Cloud, monitors, jobs, time |
| `lint/catalog.md` | Linters: program, checked files, ignore comment, source layout, shared rules, rules of each linter |
