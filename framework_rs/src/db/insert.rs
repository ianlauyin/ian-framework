use std::marker::PhantomData;

use sqlx::{Postgres, QueryBuilder};

use super::error::{invalid_query, map_query_error};
use super::executor::Executor;
use super::expr::{Assignment, push_columns, push_ident};
use super::model::Model;
use crate::exception::Exception;

enum InsertSource<'a, M> {
    Single(&'a M),
    Many(&'a [M]),
    Values(Vec<Assignment<'a>>),
}

enum ConflictClause<'a> {
    DoNothing(&'a [&'static str]),
    DoUpdate {
        target: &'a [&'static str],
        updates: Vec<Assignment<'a>>,
    },
}

pub struct ModelInsert;

pub struct ValuesInsert;

pub struct InsertQuery<'a, M, Mode = ModelInsert> {
    source: InsertSource<'a, M>,
    conflict: Option<ConflictClause<'a>>,
    marker: PhantomData<fn() -> (M, Mode)>,
}

impl<'a, M: Model> InsertQuery<'a, M, ModelInsert> {
    pub(crate) const fn from_model(model: &'a M) -> Self {
        Self {
            source: InsertSource::Single(model),
            conflict: None,
            marker: PhantomData,
        }
    }

    pub(crate) const fn from_models(models: &'a [M]) -> Self {
        Self {
            source: InsertSource::Many(models),
            conflict: None,
            marker: PhantomData,
        }
    }
}

impl<'a, M: Model> InsertQuery<'a, M, ValuesInsert> {
    pub(crate) const fn from_values() -> Self {
        Self {
            source: InsertSource::Values(Vec::new()),
            conflict: None,
            marker: PhantomData,
        }
    }

    pub fn set(mut self, assignment: Assignment<'a>) -> Self {
        if let InsertSource::Values(values) = &mut self.source {
            values.push(assignment);
        }
        self
    }
}

impl<'a, M: Model, Mode> InsertQuery<'a, M, Mode> {
    pub fn on_conflict_do_nothing(mut self, target: &'a [&'static str]) -> Self {
        self.conflict = Some(ConflictClause::DoNothing(target));
        self
    }

    pub fn on_conflict_do_update(
        mut self,
        target: &'a [&'static str],
        updates: Vec<Assignment<'a>>,
    ) -> Self {
        self.conflict = Some(ConflictClause::DoUpdate { target, updates });
        self
    }

    pub fn to_sql(self) -> Result<String, Exception> {
        Ok(self.build_insert(false)?.into_string())
    }

    pub async fn execute<'e, E>(self, exec: E) -> Result<u64, Exception>
    where
        E: Executor<'e>,
    {
        if matches!(self.source, InsertSource::Many([])) {
            return Ok(0);
        }
        let mut builder = self.build_insert(false)?;
        let result = builder
            .build()
            .execute(exec.into_pg_executor())
            .await
            .map_err(map_query_error)?;
        Ok(result.rows_affected())
    }

    pub async fn returning<'e, E>(self, exec: E) -> Result<M, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_insert(true)?;
        builder
            .build_query_as::<M>()
            .fetch_one(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn returning_optional<'e, E>(self, exec: E) -> Result<Option<M>, Exception>
    where
        E: Executor<'e>,
    {
        let mut builder = self.build_insert(true)?;
        builder
            .build_query_as::<M>()
            .fetch_optional(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    pub async fn returning_all<'e, E>(self, exec: E) -> Result<Vec<M>, Exception>
    where
        E: Executor<'e>,
    {
        if matches!(self.source, InsertSource::Many([])) {
            return Ok(Vec::new());
        }
        let mut builder = self.build_insert(true)?;
        builder
            .build_query_as::<M>()
            .fetch_all(exec.into_pg_executor())
            .await
            .map_err(map_query_error)
    }

    fn build_insert(self, returning: bool) -> Result<QueryBuilder<Postgres>, Exception> {
        let mut builder = QueryBuilder::new("INSERT INTO ");
        push_ident(&mut builder, M::TABLE);

        match self.source {
            InsertSource::Single(model) => {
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
            }
            InsertSource::Many(models) => {
                if models.is_empty() {
                    return Err(invalid_query("insert_many requires at least one model"));
                }
                if M::INSERT_COLUMNS.is_empty() {
                    return Err(invalid_query(
                        "insert_many requires at least one non-generated column",
                    ));
                }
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
            }
            InsertSource::Values(assignments) => {
                if assignments.is_empty() {
                    builder.push(" DEFAULT VALUES");
                } else {
                    let cols: Vec<&str> = assignments.iter().map(Assignment::column).collect();
                    builder.push(" (");
                    push_columns(&mut builder, &cols);
                    builder.push(") VALUES (");
                    for (index, assignment) in assignments.into_iter().enumerate() {
                        if index > 0 {
                            builder.push(", ");
                        }
                        assignment.push_value(&mut builder);
                    }
                    builder.push(")");
                }
            }
        }

        if let Some(conflict) = self.conflict {
            push_conflict(&mut builder, conflict)?;
        }

        if returning {
            builder.push(" RETURNING ");
            push_columns(&mut builder, M::COLUMNS);
        }

        Ok(builder)
    }
}

fn push_conflict(
    builder: &mut QueryBuilder<Postgres>,
    conflict: ConflictClause<'_>,
) -> Result<(), Exception> {
    match conflict {
        ConflictClause::DoNothing(target) => {
            builder.push(" ON CONFLICT");
            if !target.is_empty() {
                builder.push(" (");
                push_columns(builder, target);
                builder.push(")");
            }
            builder.push(" DO NOTHING");
        }
        ConflictClause::DoUpdate { target, updates } => {
            if target.is_empty() {
                return Err(invalid_query(
                    "on_conflict_do_update requires target columns",
                ));
            }
            if updates.is_empty() {
                return Err(invalid_query(
                    "on_conflict_do_update requires at least one assignment",
                ));
            }
            builder.push(" ON CONFLICT (");
            push_columns(builder, target);
            builder.push(") DO UPDATE SET ");
            for (index, assignment) in updates.into_iter().enumerate() {
                if index > 0 {
                    builder.push(", ");
                }
                assignment.push_set(builder);
            }
        }
    }
    Ok(())
}
