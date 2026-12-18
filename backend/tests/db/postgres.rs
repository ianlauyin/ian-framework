use std::env;
use std::path::Path;

use chrono::DateTime;
use chrono::Utc;
use serde::Deserialize;
use serde::Serialize;
use sqlx::migrate::Migrator;

use ian_framework_backend::app_error;
use ian_framework_backend::db;
use ian_framework_backend::db::DB_CHECK_VIOLATION;
use ian_framework_backend::db::DB_FOREIGN_KEY_VIOLATION;
use ian_framework_backend::db::DB_INVALID_QUERY;
use ian_framework_backend::db::DB_NOT_FOUND;
use ian_framework_backend::db::DB_NOT_NULL_VIOLATION;
use ian_framework_backend::db::DB_QUERY_FAILED;
use ian_framework_backend::db::DB_UNIQUE_VIOLATION;
use ian_framework_backend::db::Json;
use ian_framework_backend::db::PgPoolOptions;
use ian_framework_backend::db::PostgresPool;
use ian_framework_backend::db::TableModel;

const TEST_ERR: &str = "TEST_ROLLBACK";

const MIGRATIONS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/db/migrations");

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AccountMeta {
    role: String,
    tier: i32,
}

#[derive(Debug, Clone, PartialEq, TableModel)]
#[model(table = "orm_accounts")]
struct Account {
    #[model(pk, generated)]
    id: i64,
    email: String,
    name: String,
    #[model(column = "team_name")]
    team: Option<String>,
    points: i64,
    #[model(json)]
    meta: AccountMeta,
    #[model(generated)]
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, TableModel)]
#[model(table = "orm_items")]
struct Item {
    #[model(pk)]
    account_id: i64,
    #[model(pk)]
    code: String,
    label: String,
}

async fn connect_test_db() -> Option<PostgresPool> {
    let url = env::var("IAN_FRAMEWORK_TEST_DB_URL").ok()?;
    let db = PostgresPool::connect(&url, PgPoolOptions::new().max_connections(4))
        .await
        .unwrap();
    db::raw_sql!("DROP TABLE IF EXISTS orm_items, orm_accounts, _sqlx_migrations")
        .execute(&db)
        .await
        .unwrap();
    let migrator = Migrator::new(Path::new(MIGRATIONS)).await.unwrap();
    db.run_migrations(&migrator).await.unwrap();
    db.run_migrations(&migrator).await.unwrap();
    Some(db)
}

#[tokio::test]
async fn postgres_crud_transactions_and_error_codes() {
    let Some(db) = connect_test_db().await else {
        return;
    };

    let alice = verify_insert_and_select(&db).await;
    verify_insert_or_ignore(&db, &alice).await;
    verify_update_delete_constraints_and_tx(&db, &alice).await;
    verify_returns(&db).await;

    db.close().await;
}

async fn verify_insert_and_select(db: &PostgresPool) -> Account {
    let alice_in = Account {
        id: 0,
        email: "alice@example.com".to_owned(),
        name: "Alice".to_owned(),
        team: Some("core".to_owned()),
        points: 10,
        meta: AccountMeta {
            role: "admin".to_owned(),
            tier: 2,
        },
        created_at: Utc::now(),
    };
    let alice = db::insert!(db, &alice_in).await.unwrap();
    assert!(alice.id > 0);
    assert_eq!(alice.email, "alice@example.com");
    assert_eq!(alice.team.as_deref(), Some("core"));
    assert_eq!(alice.meta, alice_in.meta);

    let duplicate = db::insert!(db, &alice_in).await.unwrap_err();
    assert_eq!(duplicate.code(), DB_UNIQUE_VIOLATION);

    let bob_in = Account {
        email: "bob@example.com".to_owned(),
        name: "Bob".to_owned(),
        team: None,
        points: 0,
        meta: AccountMeta {
            role: "member".to_owned(),
            tier: 1,
        },
        ..alice_in.clone()
    };
    let carol_in = Account {
        email: "carol@example.com".to_owned(),
        name: "Carol".to_owned(),
        team: Some("core".to_owned()),
        meta: AccountMeta {
            role: "member".to_owned(),
            tier: 3,
        },
        ..bob_in.clone()
    };
    let batch = db::insert_batch!(db, &[bob_in, carol_in]).await.unwrap();
    assert_eq!(batch, 2);
    let empty: &[Account] = &[];
    assert_eq!(db::insert_batch!(db, empty).await.unwrap(), 0);

    verify_select_filters(db, &alice).await;
    alice
}

async fn verify_select_filters(db: &PostgresPool, alice: &Account) {
    let found_one = db::select_optional!(db, Account::id.eq(alice.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(&found_one, alice);

    let found_multi = db::select_optional!(
        db,
        [
            Account::email.eq("alice@example.com"),
            Account::team.eq("core"),
        ],
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(found_multi.id, alice.id);

    let missing = db::select_optional!(db, Account::id.eq(999_999))
        .await
        .unwrap();
    assert!(missing.is_none());

    let core_team = db::select_all!(db, Account::team.eq("core")).await.unwrap();
    assert_eq!(core_team.len(), 2);

    let filtered = db::select_all!(
        db,
        &[
            Account::team.eq("core"),
            Account::email.ilike("%@example.com")
        ]
    )
    .await
    .unwrap();
    assert_eq!(filtered.len(), 2);

    let newest = db::select_all!(
        db,
        &[Account::team.eq("core")],
        order_by = &[Account::id.desc()],
        limit = 1,
    )
    .await
    .unwrap();
    assert_eq!(newest.len(), 1);
    assert_eq!(newest[0].email, "carol@example.com");

    let by_name = db::select_all!(db, &[], order_by = &[Account::name.asc()])
        .await
        .unwrap();
    let names: Vec<&str> = by_name.iter().map(|a| a.name.as_str()).collect();
    let mut sorted = names.clone();
    sorted.sort_unstable();
    assert_eq!(names, sorted);

    let limited = db::select_all!(db, Account::team.eq("core"), limit = 1)
        .await
        .unwrap();
    assert_eq!(limited.len(), 1);

    let null_team = db::select_all!(db, Account::team.is_null()).await.unwrap();
    assert_eq!(null_team.len(), 1);
}

async fn verify_returns(db: &PostgresPool) {
    let erin_in = Account {
        id: 0,
        email: "erin@example.com".to_owned(),
        name: "Erin".to_owned(),
        team: Some("returns".to_owned()),
        points: 3,
        meta: AccountMeta {
            role: "member".to_owned(),
            tier: 1,
        },
        created_at: Utc::now(),
    };
    let (erin_id, erin_email) = db::insert!(db, &erin_in, returns = [Account::id, Account::email])
        .await
        .unwrap();
    assert!(erin_id > 0);
    assert_eq!(erin_email, "erin@example.com");

    let ignored = db::insert_on_conflict_do_nothing!(db, &erin_in, returns = [Account::id])
        .await
        .unwrap();
    assert!(ignored.is_none());

    let frank_in = Account {
        email: "frank@example.com".to_owned(),
        name: "Frank".to_owned(),
        ..erin_in.clone()
    };
    let frank = db::insert_on_conflict_do_nothing!(db, &frank_in, returns = [Account::name])
        .await
        .unwrap()
        .unwrap();
    assert_eq!(frank.0, "Frank");

    let grace_in = Account {
        email: "grace@example.com".to_owned(),
        name: "Grace".to_owned(),
        ..erin_in.clone()
    };
    let batch = db::insert_batch!(db, &[grace_in], returns = [Account::id, Account::name])
        .await
        .unwrap();
    assert_eq!(batch.len(), 1);
    assert_eq!(batch[0].1, "Grace");
    let empty: &[Account] = &[];
    let none = db::insert_batch!(db, empty, returns = [Account::id])
        .await
        .unwrap();
    assert!(none.is_empty());

    verify_returns_of_select_update_delete(db, erin_id, &erin_in).await;
}

async fn verify_returns_of_select_update_delete(
    db: &PostgresPool,
    erin_id: i64,
    erin_in: &Account,
) {
    let one = db::select_optional!(
        db,
        Account::id.eq(erin_id),
        returns = [Account::name, Account::team, Account::meta],
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(one.0, "Erin");
    assert_eq!(one.1.as_deref(), Some("returns"));
    assert_eq!(one.2.0, erin_in.meta);

    let names = db::select_all!(
        db,
        Account::team.eq("returns"),
        order_by = &[Account::name.asc()],
        limit = 2,
        returns = [Account::name],
    )
    .await
    .unwrap();
    assert_eq!(names, [("Erin".to_owned(),), ("Frank".to_owned(),)]);

    let locked = db
        .transaction(async |tx| {
            db::select_optional_for_update!(
                &mut *tx,
                Account::id.eq(erin_id),
                returns = [Account::points]
            )
            .await
        })
        .await
        .unwrap();
    assert_eq!(locked, Some((3,)));

    let locked_names = db
        .transaction(async |tx| {
            db::select_all_for_update!(
                &mut *tx,
                Account::team.eq("returns"),
                order_by = &[Account::name.asc()],
                limit = 2,
                returns = [Account::name],
            )
            .await
        })
        .await
        .unwrap();
    assert_eq!(locked_names, names);

    let updated = db::update!(
        db,
        Account::team.eq("returns"),
        Account::points.increment_by(2_i64),
        returns = [Account::id, Account::points],
    )
    .await
    .unwrap();
    assert_eq!(updated.len(), 3);
    assert!(updated.iter().all(|row| row.1 == 5));

    let updated_name = db::update!(
        db,
        Account::id.eq(erin_id),
        Account::name.set("Erin Updated"),
        returns = [Account::name],
    )
    .await
    .unwrap();
    assert_eq!(updated_name, [("Erin Updated".to_owned(),)]);

    let deleted = db::delete!(db, Account::id.eq(erin_id), returns = [Account::email])
        .await
        .unwrap();
    assert_eq!(deleted, [("erin@example.com".to_owned(),)]);

    let deleted_rest = db::delete!(db, Account::team.eq("returns"), returns = [Account::id])
        .await
        .unwrap();
    assert_eq!(deleted_rest.len(), 2);
}

async fn verify_insert_or_ignore(db: &PostgresPool, alice: &Account) {
    let ignored = db::insert_on_conflict_do_nothing!(db, alice).await.unwrap();
    assert!(ignored.is_none());

    let dave_in = Account {
        email: "dave@example.com".to_owned(),
        name: "Dave".to_owned(),
        team: Some("ops".to_owned()),
        ..alice.clone()
    };
    let dave = db::insert_on_conflict_do_nothing!(db, &dave_in)
        .await
        .unwrap()
        .unwrap();
    assert!(dave.id > alice.id);
    assert_eq!(dave.email, "dave@example.com");
}

async fn verify_update_delete_constraints_and_tx(db: &PostgresPool, alice: &Account) {
    let updated = db::update!(
        db,
        Account::id.eq(alice.id),
        [
            Account::name.set("Alice Updated"),
            Account::team.set_null(),
            Account::meta.set(Json(&AccountMeta {
                role: "owner".to_owned(),
                tier: 5,
            })),
        ],
    )
    .await
    .unwrap();
    assert_eq!(updated, 1);

    let reloaded = db::select_optional!(db, Account::id.eq(alice.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(reloaded.name, "Alice Updated");
    assert!(reloaded.team.is_none());
    assert_eq!(reloaded.meta.role, "owner");

    verify_typed_helpers_and_for_update(db, alice, &reloaded).await;

    let check_err = db::update!(db, Account::id.eq(alice.id), Account::name.set(""))
        .await
        .unwrap_err();
    assert_eq!(check_err.code(), DB_CHECK_VIOLATION);

    let not_null_err = db::raw_sql!(
        "UPDATE orm_accounts SET name = NULL WHERE id = $1",
        alice.id
    )
    .execute(db)
    .await
    .unwrap_err();
    assert_eq!(not_null_err.code(), DB_NOT_NULL_VIOLATION);

    let bad_item = Item {
        account_id: 999_999,
        code: "bad".to_owned(),
        label: "Bad".to_owned(),
    };
    let fk_err = db::insert!(db, &bad_item).await.unwrap_err();
    assert_eq!(fk_err.code(), DB_FOREIGN_KEY_VIOLATION);

    let item = Item {
        account_id: alice.id,
        code: "p1".to_owned(),
        label: "Plan 1".to_owned(),
    };
    let inserted_item = db::insert!(db, &item).await.unwrap();
    assert_eq!(inserted_item, item);

    let loaded_item =
        db::select_optional!(db, [Item::account_id.eq(alice.id), Item::code.eq("p1")])
            .await
            .unwrap()
            .unwrap();
    assert_eq!(loaded_item, item);

    let tx_err = db
        .transaction(async |tx| {
            let affected = db::update!(
                &mut *tx,
                Account::id.eq(alice.id),
                Account::name.set("Rolled"),
            )
            .await?;
            assert_eq!(affected, 1);
            Err::<(), _>(app_error!(code = TEST_ERR, "force rollback"))
        })
        .await
        .unwrap_err();
    assert_eq!(tx_err.code(), TEST_ERR);

    let after_rollback = db::select_optional!(db, Account::id.eq(alice.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after_rollback.name, "Alice Updated");

    verify_aborted_tx_commit_fails(db, alice).await;
    verify_handled_errors_keep_tx(db, alice).await;

    let count: i64 = db::raw_sql!(
        "SELECT COUNT(*) FROM orm_items WHERE account_id = $1",
        alice.id
    )
    .fetch_scalar(db)
    .await
    .unwrap();
    assert_eq!(count, 1);

    let deleted_items = db::delete!(db, [Item::account_id.eq(alice.id), Item::code.eq("p1")])
        .await
        .unwrap();
    assert_eq!(deleted_items, 1);

    verify_large_insert_batch(db, alice).await;

    let deleted_accounts = db::delete!(db, Account::id.eq(alice.id)).await.unwrap();
    assert_eq!(deleted_accounts, 1);
}

async fn verify_typed_helpers_and_for_update(
    db: &PostgresPool,
    alice: &Account,
    reloaded: &Account,
) {
    let typed_updated = db::update!(
        db,
        Account::id.eq(alice.id),
        [
            Account::points.increment_by(5),
            Account::created_at.set_now()
        ],
    )
    .await
    .unwrap();
    assert_eq!(typed_updated, 1);
    let after_add = db::select_optional!(db, Account::id.eq(alice.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after_add.points, 15);
    assert!(after_add.created_at >= reloaded.created_at);

    let locked = db
        .transaction(async |tx| {
            let row: Option<Account> =
                db::select_optional_for_update!(tx, Account::id.eq(alice.id)).await?;
            let missing = db::raw_sql!("SELECT id FROM orm_accounts WHERE id = $1", -1_i64)
                .fetch_scalar::<_, i64>(&mut *tx)
                .await
                .unwrap_err();
            assert_eq!(missing.code(), DB_NOT_FOUND);
            db::update!(
                tx,
                Account::id.eq(alice.id),
                Account::points.increment_by(-3)
            )
            .await?;
            Ok(row)
        })
        .await
        .unwrap()
        .unwrap();
    assert_eq!(locked.id, alice.id);
    let after_lock = db::select_optional!(db, Account::id.eq(alice.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after_lock.points, 12);
}

async fn verify_large_insert_batch(db: &PostgresPool, alice: &Account) {
    let items: Vec<Item> = (0..22_000)
        .map(|index| Item {
            account_id: alice.id,
            code: format!("b{index}"),
            label: "batch".to_owned(),
        })
        .collect();
    let err = db::insert_batch!(db, &items).await.unwrap_err();
    assert_eq!(err.code(), DB_INVALID_QUERY);

    let rows: i64 = db::raw_sql!("SELECT COUNT(*) FROM orm_items WHERE label = 'batch'")
        .fetch_scalar(db)
        .await
        .unwrap();
    assert_eq!(rows, 0);
}

async fn verify_aborted_tx_commit_fails(db: &PostgresPool, alice: &Account) {
    let mut tx = db.begin().await.unwrap();
    db::update!(
        &mut tx,
        Account::id.eq(alice.id),
        Account::name.set("Lost Write"),
    )
    .await
    .unwrap();
    let dup = db::insert!(&mut tx, alice).await.unwrap_err();
    assert_eq!(dup.code(), DB_UNIQUE_VIOLATION);

    let commit_err = tx.commit().await.unwrap_err();
    assert_eq!(commit_err.code(), DB_QUERY_FAILED);

    let still = db::select_optional!(db, Account::id.eq(alice.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(still.name, "Alice Updated");
}

async fn verify_handled_errors_keep_tx(db: &PostgresPool, alice: &Account) {
    let mut tx = db.begin().await.unwrap();
    db::update!(
        &mut tx,
        Account::id.eq(alice.id),
        Account::points.increment_by(1)
    )
    .await
    .unwrap();

    let decode_err = db::raw_sql!("SELECT 'x'::text")
        .fetch_scalar::<_, i64>(&mut tx)
        .await
        .unwrap_err();
    assert_eq!(decode_err.code(), DB_INVALID_QUERY);

    let items: Vec<Item> = (0..22_000)
        .map(|index| Item {
            account_id: alice.id,
            code: format!("s{index}"),
            label: "too_large".to_owned(),
        })
        .collect();
    let batch_err = db::insert_batch!(&mut tx, &items).await.unwrap_err();
    assert_eq!(batch_err.code(), DB_INVALID_QUERY);

    tx.commit().await.unwrap();
    let kept = db::select_optional!(db, Account::id.eq(alice.id))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(kept.points, 13);
}
