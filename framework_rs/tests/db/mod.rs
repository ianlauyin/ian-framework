mod postgres;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use ian_framework_rs::db::{Condition, DB_INVALID_QUERY, DB_URL_INVALID, Json, Model, parse_url};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Meta {
    role: String,
    active: bool,
}

#[derive(Debug, Clone, PartialEq, Model)]
#[model(table = "users")]
struct User {
    #[model(pk, generated)]
    id: i64,
    email: String,
    name: String,
    #[model(column = "team_name")]
    team: Option<String>,
    #[model(json)]
    meta: Meta,
    #[model(generated)]
    created_at: DateTime<Utc>,
}

impl User {
    fn display_label(&self) -> String {
        format!("{} <{}>", self.name, self.email)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Model)]
struct UserProfile {
    #[model(pk)]
    account_id: i64,
    #[model(pk)]
    code: String,
    bio: Option<String>,
}

#[test]
fn parse_url_accepts_postgres_schemes() {
    parse_url("postgres://user:pass@localhost:5432/app").unwrap();
    parse_url("postgresql://user:pass@localhost:5432/app?sslmode=require").unwrap();
}

#[test]
fn parse_url_rejects_other_schemes_without_leaking_url() {
    let err = parse_url("mysql://secret_user:secret_pass@localhost:3306/app").unwrap_err();
    assert_eq!(err.code(), DB_URL_INVALID);
    assert!(!err.message().contains("secret_pass"));
    assert!(!err.message().contains("mysql"));
}

#[test]
fn model_metadata_and_inherent_impl_work() {
    assert_eq!(User::TABLE, "users");
    assert_eq!(
        User::COLUMNS,
        &["id", "email", "name", "team_name", "meta", "created_at"]
    );
    assert_eq!(User::PRIMARY_KEY, &["id"]);
    assert_eq!(
        User::INSERT_COLUMNS,
        &["email", "name", "team_name", "meta"]
    );
    assert_eq!(User::COL.team.name(), "team_name");

    assert_eq!(UserProfile::TABLE, "user_profile");
    assert_eq!(UserProfile::PRIMARY_KEY, &["account_id", "code"]);

    let user = User {
        id: 1,
        email: "a@b.com".to_owned(),
        name: "Alice".to_owned(),
        team: None,
        meta: Meta {
            role: "admin".to_owned(),
            active: true,
        },
        created_at: Utc::now(),
    };
    assert_eq!(user.display_label(), "Alice <a@b.com>");
}

#[test]
fn select_sql_generation_covers_clauses() {
    let ids = [1_i64, 2, 3];
    let sql = User::select()
        .distinct()
        .filter(User::COL.email.ilike("%@example.com"))
        .filter(
            User::COL
                .team
                .is_null()
                .or(User::COL.team.eq("core"))
                .and(User::COL.id.any(&ids[..])),
        )
        .order_by(User::COL.created_at.desc().nulls_last())
        .order_by(User::COL.id.asc())
        .limit(20)
        .offset(40)
        .for_update_skip_locked()
        .to_sql();

    assert_eq!(
        sql,
        "SELECT DISTINCT \"id\", \"email\", \"name\", \"team_name\", \"meta\", \"created_at\" \
         FROM \"users\" \
         WHERE \"email\" ILIKE $1 \
         AND ((\"team_name\" IS NULL OR \"team_name\" = $2) AND \"id\" = ANY($3)) \
         ORDER BY \"created_at\" DESC NULLS LAST, \"id\" ASC \
         LIMIT $4 OFFSET $5 FOR UPDATE SKIP LOCKED"
    );
}

#[test]
fn condition_combinators_generate_expected_sql() {
    let sql = User::select()
        .filter(Condition::all(vec![
            User::COL.id.gt(10),
            User::COL.id.lte(100),
            User::COL.name.ne("blocked"),
            User::COL.team.is_distinct_from("legacy"),
            Condition::any_of(vec![
                User::COL.name.like("A%"),
                User::COL.team.is_not_null().negate(),
            ]),
        ]))
        .to_sql();

    assert_eq!(
        sql,
        "SELECT \"id\", \"email\", \"name\", \"team_name\", \"meta\", \"created_at\" \
         FROM \"users\" \
         WHERE (\"id\" > $1 AND \"id\" <= $2 AND \"name\" <> $3 \
         AND \"team_name\" IS DISTINCT FROM $4 \
         AND (\"name\" LIKE $5 OR NOT (\"team_name\" IS NOT NULL)))"
    );
}

#[test]
fn insert_sql_generation_covers_single_many_values_and_conflict() {
    let user = User {
        id: 0,
        email: "alice@example.com".to_owned(),
        name: "Alice".to_owned(),
        team: Some("core".to_owned()),
        meta: Meta {
            role: "admin".to_owned(),
            active: true,
        },
        created_at: Utc::now(),
    };

    let single = User::insert(&user)
        .on_conflict_do_nothing(&[User::COL.email.name()])
        .to_sql()
        .unwrap();
    assert_eq!(
        single,
        "INSERT INTO \"users\" (\"email\", \"name\", \"team_name\", \"meta\") \
         VALUES ($1, $2, $3, $4) ON CONFLICT (\"email\") DO NOTHING"
    );

    let upsert = User::insert_values()
        .set(User::COL.email.set("bob@example.com"))
        .set(User::COL.name.set("Bob"))
        .set(User::COL.meta.set(Json(&user.meta)))
        .on_conflict_do_update(
            &[User::COL.email.name()],
            vec![User::COL.name.set("Bob Updated")],
        )
        .to_sql()
        .unwrap();
    assert_eq!(
        upsert,
        "INSERT INTO \"users\" (\"email\", \"name\", \"meta\") \
         VALUES ($1, $2, $3) ON CONFLICT (\"email\") DO UPDATE SET \"name\" = $4"
    );

    let batch = User::insert_many(&[user.clone(), user]).to_sql().unwrap();
    assert_eq!(
        batch,
        "INSERT INTO \"users\" (\"email\", \"name\", \"team_name\", \"meta\") \
         VALUES ($1, $2, $3, $4), ($5, $6, $7, $8)"
    );

    let empty_err = User::insert_many(&[]).to_sql().unwrap_err();
    assert_eq!(empty_err.code(), DB_INVALID_QUERY);
}

#[test]
fn update_and_delete_sql_generation() {
    let update_sql = User::update()
        .set(User::COL.name.set("Updated"))
        .set(User::COL.team.set_null())
        .set(User::COL.created_at.set_raw("now()"))
        .filter(User::COL.id.eq(7))
        .to_sql()
        .unwrap();
    assert_eq!(
        update_sql,
        "UPDATE \"users\" SET \"name\" = $1, \"team_name\" = NULL, \"created_at\" = now() \
         WHERE \"id\" = $2"
    );

    let empty_update = User::update()
        .filter(User::COL.id.eq(7))
        .to_sql()
        .unwrap_err();
    assert_eq!(empty_update.code(), DB_INVALID_QUERY);

    let delete_sql = User::delete()
        .filter(User::COL.id.not_any(&[1_i64, 2][..]))
        .filter(Condition::raw("team_name = 'guest' OR team_name = 'trial'"))
        .to_sql();
    assert_eq!(
        delete_sql,
        "DELETE FROM \"users\" WHERE NOT (\"id\" = ANY($1)) \
         AND (team_name = 'guest' OR team_name = 'trial')"
    );
}
