# DB: results and `returns`

- Without `returns`, `select_one!`, `select_one_for_update!`, `select_all!`, `select_all_for_update!`, and `insert!` give the model. `insert_batch!`, `update!`, and `delete!` give the row count and have no `RETURNING` clause, so a batch moves no rows back.
- Each operation macro other than `db::sql!` accepts an optional last argument `returns`.
- `returns = [Model::a, Model::b]` gives a tuple of the values of those columns, in the order of the list, and the SQL reads only those columns. One column gives a tuple of one value, so each list has the same form. A list has 1 to 8 columns.
- With `returns`, `insert_batch!`, `update!`, and `delete!` add a `RETURNING` clause and give a `Vec` with one item for each changed row.
- `insert!` with `on_conflict = ignore` gives an `Option`: `None` when the row is not written. It does not return the row that is already there.
- `insert!` with `on_conflict = replace` gives the written row, the same as `insert!` with no conflict argument.
- `insert_batch!` with `on_conflict` gives the count of the rows that are written, or with `returns`, one item for each row that is written. With `replace`, a replaced row is a written row.
- `conflict_returns` has the same list form as `returns`. With it, `insert!` gives an `Option`: the old values when the primary key was already stored, and `None` when the row is new. `insert_batch!` gives a `Vec` with one item for each stored row. `returns` cannot go with `conflict_returns`.
- `returns` does not accept a struct type, because the form without `returns` already gives the model for a select and an insert. Thus `insert_batch!`, `update!`, and `delete!` cannot give the full model.
