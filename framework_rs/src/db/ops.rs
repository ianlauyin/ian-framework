use super::builder::PgQueryBuilder;
use super::error::{invalid_query, map_query_error};
use super::executor::Executor;
use super::expr::{
    Assignment, Condition, IntoAssignments, IntoConditions, push_columns, push_ident,
};
use super::model::Model;
use crate::exception::Exception;

pub async fn select_one<'e, 'a, E, M, C>(exec: E, conditions: C) -> Result<Option<M>, Exception>
where
    E: Executor<'e>,
    M: Model,
    C: IntoConditions<'a, M>,
{
    build_select::<M>(conditions.into_conditions(), Some(1))
        .build_query_as::<M>()?
        .fetch_optional(exec.into_pg_executor())
        .await
        .map_err(map_query_error)
}

pub async fn select_all<'e, 'a, E, M, C>(exec: E, conditions: C) -> Result<Vec<M>, Exception>
where
    E: Executor<'e>,
    M: Model,
    C: IntoConditions<'a, M>,
{
    build_select::<M>(conditions.into_conditions(), None)
        .build_query_as::<M>()?
        .fetch_all(exec.into_pg_executor())
        .await
        .map_err(map_query_error)
}

pub async fn insert<'e, E, M>(exec: E, model: &M) -> Result<M, Exception>
where
    E: Executor<'e>,
    M: Model,
{
    build_insert(model)
        .build_query_as::<M>()?
        .fetch_one(exec.into_pg_executor())
        .await
        .map_err(map_query_error)
}

pub async fn insert_batch<'e, E, M>(exec: E, models: &[M]) -> Result<Vec<M>, Exception>
where
    E: Executor<'e>,
    M: Model,
{
    if models.is_empty() {
        return Ok(Vec::new());
    }
    build_insert_batch(models)?
        .build_query_as::<M>()?
        .fetch_all(exec.into_pg_executor())
        .await
        .map_err(map_query_error)
}

pub async fn update<'e, 'a, E, M, C, A>(
    exec: E,
    conditions: C,
    assignments: A,
) -> Result<u64, Exception>
where
    E: Executor<'e>,
    M: Model,
    C: IntoConditions<'a, M>,
    A: IntoAssignments<'a, M>,
{
    let result = build_update::<M>(conditions.into_conditions(), assignments.into_assignments())?
        .build()?
        .execute(exec.into_pg_executor())
        .await
        .map_err(map_query_error)?;
    Ok(result.rows_affected())
}

pub async fn delete<'e, 'a, E, M, C>(exec: E, conditions: C) -> Result<u64, Exception>
where
    E: Executor<'e>,
    M: Model,
    C: IntoConditions<'a, M>,
{
    let result = build_delete::<M>(conditions.into_conditions())?
        .build()?
        .execute(exec.into_pg_executor())
        .await
        .map_err(map_query_error)?;
    Ok(result.rows_affected())
}

fn build_select<M: Model>(filters: Vec<Condition<'_, M>>, limit: Option<i64>) -> PgQueryBuilder {
    let mut builder = PgQueryBuilder::new("SELECT ");
    push_columns(&mut builder, M::COLUMNS);
    builder.push(" FROM ");
    push_ident(&mut builder, M::TABLE);
    push_where(&mut builder, filters);
    if let Some(limit) = limit {
        builder.push(" LIMIT ");
        builder.push_bind(limit);
    }
    builder
}

fn build_insert<M: Model>(model: &M) -> PgQueryBuilder {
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
    builder.push(" RETURNING ");
    push_columns(&mut builder, M::COLUMNS);
    builder
}

fn build_insert_batch<M: Model>(models: &[M]) -> Result<PgQueryBuilder, Exception> {
    if M::INSERT_COLUMNS.is_empty() {
        return Err(invalid_query(
            "insert_batch requires at least one non-generated column",
        ));
    }
    let mut builder = PgQueryBuilder::new("INSERT INTO ");
    push_ident(&mut builder, M::TABLE);
    builder.push(" (");
    push_columns(&mut builder, M::INSERT_COLUMNS);
    builder.push(") VALUES ");
    for (index, model) in models.iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        builder.push("(");
        let mut separated = builder.separated(", ");
        model.push_insert_values(&mut separated);
        builder.push(")");
    }
    builder.push(" RETURNING ");
    push_columns(&mut builder, M::COLUMNS);
    Ok(builder)
}

fn build_update<M: Model>(
    filters: Vec<Condition<'_, M>>,
    assignments: Vec<Assignment<'_, M>>,
) -> Result<PgQueryBuilder, Exception> {
    if filters.is_empty() {
        return Err(invalid_query("update requires at least one condition"));
    }
    if assignments.is_empty() {
        return Err(invalid_query("update requires at least one assignment"));
    }
    let mut builder = PgQueryBuilder::new("UPDATE ");
    push_ident(&mut builder, M::TABLE);
    builder.push(" SET ");
    for (index, assignment) in assignments.into_iter().enumerate() {
        if index > 0 {
            builder.push(", ");
        }
        assignment.push_set(&mut builder);
    }
    push_where(&mut builder, filters);
    Ok(builder)
}

fn build_delete<M: Model>(filters: Vec<Condition<'_, M>>) -> Result<PgQueryBuilder, Exception> {
    if filters.is_empty() {
        return Err(invalid_query("delete requires at least one condition"));
    }
    let mut builder = PgQueryBuilder::new("DELETE FROM ");
    push_ident(&mut builder, M::TABLE);
    push_where(&mut builder, filters);
    Ok(builder)
}

fn push_where<M>(builder: &mut PgQueryBuilder, filters: Vec<Condition<'_, M>>) {
    if filters.is_empty() {
        return;
    }
    builder.push(" WHERE ");
    for (index, condition) in filters.into_iter().enumerate() {
        if index > 0 {
            builder.push(" AND ");
        }
        condition.push_into(builder);
    }
}
