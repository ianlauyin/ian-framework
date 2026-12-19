mod postgres;

use chrono::DateTime;
use chrono::Utc;
use serde::Deserialize;
use serde::Serialize;
use serde::Serializer;
use serde::ser::Error as _;

use ian_framework_rs::db;
use ian_framework_rs::db::Condition;
use ian_framework_rs::db::DB_INVALID_QUERY;
use ian_framework_rs::db::Db;
use ian_framework_rs::db::Json;
use ian_framework_rs::db::Model;
use ian_framework_rs::db::PgPoolOptions;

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

#[derive(Debug, Clone, PartialEq, Eq, Model)]
struct UserProfile {
    #[model(pk)]
    account_id: i64,
    #[model(pk)]
    code: String,
    bio: Option<String>,
}

fn lazy_db() -> Db {
    let pool = PgPoolOptions::new()
        .connect_lazy("postgres://postgres:postgres@127.0.0.1:1/postgres")
        .unwrap();
    Db::from_pool(pool)
}

#[test]
fn model_metadata_and_column_constants_work() {
    assert_eq!(User::TABLE, "users");
    assert_eq!(
        User::COLUMNS,
        &["id", "email", "name", "team_name", "meta", "created_at"]
    );
    assert_eq!(
        User::INSERT_COLUMNS,
        &["email", "name", "team_name", "meta"]
    );
    assert_eq!(User::PK_COLUMNS, &["id"]);
    assert_eq!(UserProfile::PK_COLUMNS, &["account_id", "code"]);
    assert_eq!(User::id.name(), "id");
    assert_eq!(User::team.name(), "team_name");
    assert_eq!(UserProfile::TABLE, "user_profile");
    assert_eq!(UserProfile::account_id.name(), "account_id");
}

#[tokio::test]
async fn update_and_delete_reject_empty_conditions_or_assignments() {
    let db = lazy_db();
    let empty_conds: Vec<Condition<'_, User>> = Vec::new();
    let err = db::delete!(&db, empty_conds).await.unwrap_err();
    assert_eq!(err.code(), DB_INVALID_QUERY);

    let empty_conds: Vec<Condition<'_, User>> = Vec::new();
    let err = db::update!(&db, empty_conds, User::name.set("x"))
        .await
        .unwrap_err();
    assert_eq!(err.code(), DB_INVALID_QUERY);

    let err = db::update!(&db, User::id.eq(1), []).await.unwrap_err();
    assert_eq!(err.code(), DB_INVALID_QUERY);

    let empty_conds: Vec<Condition<'_, User>> = Vec::new();
    let err = db::delete!(&db, empty_conds, returns = [User::id])
        .await
        .unwrap_err();
    assert_eq!(err.code(), DB_INVALID_QUERY);

    let err = db::update!(&db, User::id.eq(1), [], returns = [User::id])
        .await
        .unwrap_err();
    assert_eq!(err.code(), DB_INVALID_QUERY);
}

#[derive(Debug, Deserialize)]
struct FailingJson;

impl Serialize for FailingJson {
    fn serialize<S: Serializer>(&self, _serializer: S) -> Result<S::Ok, S::Error> {
        Err(S::Error::custom("cannot serialize"))
    }
}

#[derive(Debug, Model)]
#[model(table = "bad_json_rows")]
struct BadJsonRow {
    #[model(pk)]
    id: i64,
    #[model(json)]
    payload: FailingJson,
}

#[tokio::test]
async fn json_encoding_errors_return_invalid_query_instead_of_panicking() {
    let db = lazy_db();
    let row = BadJsonRow {
        id: 1,
        payload: FailingJson,
    };

    let insert_err = db::insert!(&db, &row).await.unwrap_err();
    assert_eq!(insert_err.code(), DB_INVALID_QUERY);

    let update_err = db::update!(
        &db,
        BadJsonRow::id.eq(1),
        BadJsonRow::payload.set(Json(&row.payload)),
    )
    .await
    .unwrap_err();
    assert_eq!(update_err.code(), DB_INVALID_QUERY);

    let select_err = db::select_one!(&db, BadJsonRow::payload.eq(Json(&row.payload)))
        .await
        .unwrap_err();
    assert_eq!(select_err.code(), DB_INVALID_QUERY);
}

fn assert_send<T: Send>(_value: T) {}

#[tokio::test]
async fn insert_on_conflict_futures_are_send() {
    let db = lazy_db();
    let profile = UserProfile {
        account_id: 1,
        code: "a".to_owned(),
        bio: None,
    };
    let profiles = vec![profile.clone()];

    assert_send(async move {
        let _ = db::insert_batch!(&db, &profiles, on_conflict = ignore).await;
        let _: Option<(String,)> = db::insert!(
            &db,
            &profile,
            on_conflict = replace,
            conflict_returns = [UserProfile::code],
        )
        .await
        .unwrap_or_default();
        let _: Vec<(i64, String)> = db::insert_batch!(
            &db,
            &profiles,
            on_conflict = ignore,
            returns = [UserProfile::account_id, UserProfile::code],
        )
        .await
        .unwrap_or_default();
        let _: Vec<(i64, String)> = db::insert_batch!(
            &db,
            &profiles,
            on_conflict = ignore,
            conflict_returns = [UserProfile::account_id, UserProfile::code],
        )
        .await
        .unwrap_or_default();
        let _ = db::insert!(&db, &profile, on_conflict = replace).await;
        let _ = db::insert_batch!(&db, &profiles, on_conflict = replace).await;
        let _: Vec<(String,)> = db::insert_batch!(
            &db,
            &profiles,
            on_conflict = replace,
            returns = [UserProfile::code],
        )
        .await
        .unwrap_or_default();
    });
}

#[tokio::test]
async fn query_futures_are_send() {
    let db = lazy_db();
    let profile = UserProfile {
        account_id: 1,
        code: "a".to_owned(),
        bio: None,
    };
    let profiles = vec![profile.clone()];

    assert_send(async move {
        let _ = db::select_one!(&db, User::id.eq(1)).await;
        if let Ok(mut tx) = db.begin().await {
            let _ = db::select_one_for_update!(&mut tx, User::id.eq(1)).await;
            let _ = db::select_all_for_update!(&mut tx, User::id.gt(1), limit = 10).await;
        }
        let _ = db::select_all!(&db, User::id.eq(1)).await;
        let _ = db::select_all!(
            &db,
            User::id.gt(1),
            order_by = &[User::name.asc(), User::id.desc()],
            limit = 10,
        )
        .await;
        let _ = db::insert!(&db, &profile).await;
        let _ = db::insert!(&db, &profile, on_conflict = ignore).await;
        let _ = db::insert_batch!(&db, &profiles).await;
        let _ = db::update!(&db, User::id.eq(1), User::name.set("x")).await;
        let _ = db::delete!(&db, User::id.eq(1)).await;
        let _: Option<(i64, Option<String>)> =
            db::select_one!(&db, User::id.eq(1), returns = [User::id, User::team])
                .await
                .unwrap_or_default();
        if let Ok(mut tx) = db.begin().await {
            let _: Option<(String,)> =
                db::select_one_for_update!(&mut tx, &[User::id.eq(1)], returns = [User::name])
                    .await
                    .unwrap_or_default();
        }
        let _: Vec<(i64, Json<Meta>)> = db::select_all!(
            &db,
            &[],
            order_by = &[User::id.desc()],
            limit = 10,
            returns = [User::id, User::meta],
        )
        .await
        .unwrap_or_default();
        let _: Option<(i64,)> = db::insert!(&db, &profile, returns = [UserProfile::account_id])
            .await
            .ok();
        let _: Option<(String,)> = db::insert!(
            &db,
            &profile,
            on_conflict = ignore,
            returns = [UserProfile::code]
        )
        .await
        .unwrap_or_default();
        let _: Vec<(i64, String)> = db::insert_batch!(
            &db,
            &profiles,
            returns = [UserProfile::account_id, UserProfile::code],
        )
        .await
        .unwrap_or_default();
        let _: Vec<(String,)> = db::update!(
            &db,
            User::id.eq(1),
            User::name.set("x"),
            returns = [User::name]
        )
        .await
        .unwrap_or_default();
        let _: Vec<(i64,)> = db::update!(
            &db,
            &[User::id.eq(1)],
            &[User::name.set("x")],
            returns = [User::id],
        )
        .await
        .unwrap_or_default();
        let _: Vec<(String,)> = db::delete!(&db, User::id.eq(1), returns = [User::email])
            .await
            .unwrap_or_default();
        let _ = db::sql!("SELECT $1", 1_i32).execute(&db).await;
        let _ = db::sql!("SELECT $1", 1_i32)
            .fetch_scalar::<_, i32>(&db)
            .await;
        let _ = db::sql!("SELECT $1", 1_i32)
            .fetch_scalar_optional::<_, i32>(&db)
            .await;
        let _ = db::sql!("SELECT $1", 1_i32)
            .fetch_all::<_, (i32,)>(&db)
            .await;
        let _ = db::sql!("SELECT $1", 1_i32)
            .fetch_one::<_, (i32,)>(&db)
            .await;
        let _ = db::sql!("SELECT $1", 1_i32)
            .fetch_optional::<_, (i32,)>(&db)
            .await;
    });
}
