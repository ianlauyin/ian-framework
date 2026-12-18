# DB row projections and results

- Without `returns`, `select_optional!`, `select_optional_for_update!`, `select_all!`, `select_all_for_update!`, `insert!`, and `insert_on_conflict_do_nothing!` give the model. `insert_batch!`, `update!`, and `delete!` give the row count and have no `RETURNING` clause, so a batch moves no rows back.
- Each operation macro other than `db::raw_sql!` accepts an optional last argument `returns`.
- `returns = [TableModel::a, TableModel::b]` gives a tuple of the values of those columns, in the order of the list, and the SQL reads only those columns. One column gives a tuple of one value, so each list has the same form. A list has 1 to 8 columns.
- With `returns`, `insert_batch!`, `update!`, and `delete!` add a `RETURNING` clause and give a `Vec` with one item for each changed row.
- `returns` does not accept a struct type, because the form without `returns` already gives the model for a select and an insert. Thus `insert_batch!`, `update!`, and `delete!` cannot give the full model.
