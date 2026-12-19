use super::Conflict;
use crate::db::error::DB_INVALID_QUERY;
use crate::db::model::Model;
use crate::db::ops::push_returning;
use crate::db::query::builder::PgQueryBuilder;
use crate::db::query::builder::push_columns;
use crate::db::query::builder::push_ident;
use crate::db::query::returning::Returning;
use crate::exception;
use crate::exception::Exception;

const MAX_BINDS: usize = u16::MAX as usize;

pub(super) fn build_insert<M: Model>(
    model: &M,
    conflict: Conflict,
    returns: &impl Returning<M>,
) -> Result<PgQueryBuilder, Exception> {
    let mut builder = PgQueryBuilder::new("INSERT INTO ");
    push_ident(&mut builder, M::TABLE);
    if M::INSERT_COLUMNS.is_empty() {
        builder.push(" DEFAULT VALUES");
    } else {
        builder.push(" (");
        push_columns(&mut builder, M::INSERT_COLUMNS);
        builder.push(") VALUES (");
        let mut separated = builder.separated(", ");
        model.push_insert_values(&mut separated);
        builder.push(")");
    }
    push_conflict::<M>(&mut builder, conflict)?;
    Ok(push_returning(builder, returns))
}

pub(super) fn build_insert_batch<M: Model>(
    models: &[M],
    conflict: Conflict,
) -> Result<PgQueryBuilder, Exception> {
    let mut builder = PgQueryBuilder::new("INSERT INTO ");
    push_ident(&mut builder, M::TABLE);
    builder.push(" (");
    push_columns(&mut builder, M::INSERT_COLUMNS);
    builder.push(") ");
    push_values(&mut builder, models)?;
    push_conflict::<M>(&mut builder, conflict)?;
    Ok(builder)
}

pub(super) fn build_conflict_returning<M: Model>(
    models: &[M],
    conflict: Conflict,
    conflict_returns: &impl Returning<M>,
) -> Result<PgQueryBuilder, Exception> {
    if M::PK_COLUMNS.is_empty()
        || M::PK_COLUMNS
            .iter()
            .any(|key| !M::INSERT_COLUMNS.contains(key))
    {
        return Err(exception!(
            code = DB_INVALID_QUERY,
            "conflict_returns requires a primary key of non-generated columns"
        ));
    }
    let mut builder = PgQueryBuilder::new("WITH input (");
    push_columns(&mut builder, M::INSERT_COLUMNS);
    builder.push(") AS (");
    push_values(&mut builder, models)?;
    builder.push("), written AS (INSERT INTO ");
    push_ident(&mut builder, M::TABLE);
    builder.push(" (");
    push_columns(&mut builder, M::INSERT_COLUMNS);
    builder.push(") SELECT ");
    push_columns(&mut builder, M::INSERT_COLUMNS);
    builder.push(" FROM input");
    push_conflict::<M>(&mut builder, conflict)?;
    builder.push(") SELECT ");
    for (index, column) in conflict_returns.names().into_iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        push_ident(&mut builder, M::TABLE);
        builder.push(".");
        push_ident(&mut builder, column);
    }
    builder.push(" FROM ");
    push_ident(&mut builder, M::TABLE);
    builder.push(" JOIN input ON ");
    for (index, key) in M::PK_COLUMNS.iter().enumerate() {
        if index > 0 {
            builder.push(" AND ");
        }
        push_ident(&mut builder, M::TABLE);
        builder.push(".");
        push_ident(&mut builder, key);
        builder.push(" = input.");
        push_ident(&mut builder, key);
    }
    Ok(builder)
}

fn push_conflict<M: Model>(
    builder: &mut PgQueryBuilder,
    conflict: Conflict,
) -> Result<(), Exception> {
    match conflict {
        Conflict::Error => {}
        Conflict::Ignore => {
            builder.push(" ON CONFLICT DO NOTHING");
        }
        Conflict::Replace => {
            let Some(first_key) = M::PK_COLUMNS.first() else {
                return Err(exception!(
                    code = DB_INVALID_QUERY,
                    "on_conflict = replace requires a primary key"
                ));
            };
            builder.push(" ON CONFLICT (");
            push_columns(builder, M::PK_COLUMNS);
            builder.push(") DO UPDATE SET ");
            let replaced: Vec<&str> = M::INSERT_COLUMNS
                .iter()
                .copied()
                .filter(|column| !M::PK_COLUMNS.contains(column))
                .collect();
            let replaced = if replaced.is_empty() {
                vec![*first_key]
            } else {
                replaced
            };
            for (index, column) in replaced.into_iter().enumerate() {
                if index > 0 {
                    builder.push(", ");
                }
                push_ident(builder, column);
                builder.push(" = EXCLUDED.");
                push_ident(builder, column);
            }
        }
    }
    Ok(())
}

fn push_values<M: Model>(builder: &mut PgQueryBuilder, models: &[M]) -> Result<(), Exception> {
    if M::INSERT_COLUMNS.is_empty() {
        return Err(exception!(
            code = DB_INVALID_QUERY,
            "insert_batch requires at least one non-generated column"
        ));
    }
    if models.len() * M::INSERT_COLUMNS.len() > MAX_BINDS {
        return Err(exception!(
            code = DB_INVALID_QUERY,
            "insert_batch exceeds the PostgreSQL bind limit"
        ));
    }
    builder.push("VALUES ");
    for (index, model) in models.iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        builder.push("(");
        let mut separated = builder.separated(", ");
        model.push_insert_values(&mut separated);
        builder.push(")");
    }
    Ok(())
}
