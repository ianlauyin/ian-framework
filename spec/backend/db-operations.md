# DB: operations

- Projects use `db::select_optional!`, `db::select_optional_for_update!`, `db::select_all!`, `db::select_all_for_update!`, `db::insert!`, `db::insert_on_conflict_do_nothing!`, `db::insert_batch!`, `db::update!`, `db::delete!`, and `db::raw_sql!` with an executor as the first argument.
- Each operation is a macro, so all operations have the same call form.
- A condition or an assignment list can be one value, `[a, b]`, or `&[a, b]`.
- `update` and `delete` require at least one condition.
- `select_optional_for_update` and `select_all_for_update` take `&mut PostgresTransaction`, so they run only inside a transaction.
- `select_all!` and `select_all_for_update!` accept the optional `order_by` and `limit` arguments, in that order. It has no `offset`, because PostgreSQL reads each skipped row, so a project pages with a condition on the sort key.
- `Column::set_now` writes `now()` on timestamp columns. `Column::add` adds a bound delta on numeric columns.
- `insert_on_conflict_do_nothing` writes the SQL of `insert` with `ON CONFLICT DO NOTHING` and no conflict target, so a conflict on any unique constraint is ignored. It returns `None` when the row is not written, and it does not return the row that is already there.
- `insert_batch` does not split a batch. A batch over PostgreSQL's 65,535 bind limit is `DB_INVALID_QUERY` before it is sent, because the caller must limit its batch size.
