# DB: operations

- Projects use `db::select_one!`, `db::select_one_for_update!`, `db::select_all!`, `db::select_all_for_update!`, `db::insert!`, `db::insert_batch!`, `db::update!`, `db::delete!`, and `db::sql!` with an executor as the first argument.
- Each operation is a macro, so all operations have the same call form.
- A condition or an assignment list can be one value, `[a, b]`, or `&[a, b]`.
- `update` and `delete` require at least one condition.
- `select_one_for_update` and `select_all_for_update` take `&mut Tx`, so they run only inside a transaction.
- `select_all!` and `select_all_for_update!` accept the optional `order_by` and `limit` arguments, in that order. It has no `offset`, because PostgreSQL reads each skipped row, so a project pages with a condition on the sort key.
- `Column::set_now` writes `now()` on timestamp columns. `Column::add` adds a bound delta on numeric columns.
- `insert!` and `insert_batch!` accept the optional argument `on_conflict = ignore` or `on_conflict = replace` after the model. Without it, a conflict is a `DB_UNIQUE_VIOLATION` error. There is no `insert_or_ignore!`.
- `on_conflict = ignore` adds `ON CONFLICT DO NOTHING` with no conflict target, so a conflict on any unique constraint is ignored and the stored row stays.
- `on_conflict = replace` is an upsert on the primary key, the fields with `#[model(pk)]`. A new row is inserted. A row whose primary key is already stored replaces the stored row: each non-generated column that is not in the primary key gets the new value. A model with no `pk` field is `DB_INVALID_QUERY`. A conflict on a different unique constraint is an error.
- `conflict_returns = [Model::a, Model::b]` can follow `on_conflict`. It always gives the old data: the given columns of each stored row that has the primary key of a row of the call, as it was before the statement. With `ignore`, that stored row stays. With `replace`, that stored row is replaced, so the caller can compare the values before and after.
- With `conflict_returns`, the statement gives the rows in a `VALUES` list one time, inserts from that list, and reads the stored rows with the same primary keys. PostgreSQL gives the read the data from before the statement, so the read has the old values.
- With `conflict_returns`, each primary key column must be a non-generated column, because the read joins on the values of the call. A generated primary key is `DB_INVALID_QUERY`.
- Two rows with the same primary key in one `replace` batch are a database error, because PostgreSQL cannot replace one row two times in one statement.
- Trade-off: `conflict_returns` does not give a row that a different transaction inserts while the statement runs, and with `ignore` it does not give a stored row whose conflict is on a unique constraint that is not the primary key.
- `insert_batch` does not split a batch, with or without a conflict argument. A batch over PostgreSQL's 65,535 bind limit is `DB_INVALID_QUERY` before it is sent, because the caller must limit its batch size.
