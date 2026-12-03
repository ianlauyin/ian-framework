use std::env;

use chrono::{DateTime, Utc};
use futures_util::TryStreamExt as _;
use serde::{Deserialize, Serialize};

use ian_framework_rs::db::{
    DB_CHECK_VIOLATION, DB_FOREIGN_KEY_VIOLATION, DB_NOT_FOUND, DB_NOT_NULL_VIOLATION,
    DB_UNIQUE_VIOLATION, Db, Json, Migration, Model, PgPoolOptions, raw,
};
use ian_framework_rs::exception;

const TEST_ERR: &str = "TEST_ROLLBACK";

const MIGRATIONS: &[Migration] = &[Migration::new(
    1,
    "create_accounts_and_items",
    "CREATE TABLE orm_accounts (
            id BIGSERIAL PRIMARY KEY,
            email TEXT NOT NULL UNIQUE,
            name TEXT NOT NULL CHECK (char_length(name) > 0),
            team_name TEXT,
            meta JSONB NOT NULL,
            created_at TIMESTAMPTZ NOT NULL DEFAULT now()
        );
        CREATE TABLE orm_items (
            account_id BIGINT NOT NULL REFERENCES orm_accounts(id) ON DELETE CASCADE,
            code TEXT NOT NULL,
            label TEXT NOT NULL,
            PRIMARY KEY (account_id, code)
        );",
)];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct AccountMeta {
    role: String,
    tier: i32,
}

#[derive(Debug, Clone, PartialEq, Model)]
#[model(table = "orm_accounts")]
struct Account {
    #[model(pk, generated)]
    id: i64,
    email: String,
    name: String,
    #[model(column = "team_name")]
    team: Option<String>,
    #[model(json)]
    meta: AccountMeta,
    #[model(generated)]
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, PartialEq, Eq, Model)]
#[model(table = "orm_items")]
struct Item {
    #[model(pk)]
    account_id: i64,
    #[model(pk)]
    code: String,
    label: String,
}

async fn connect_test_db() -> Option<Db> {
    let url = env::var("IAN_FRAMEWORK_TEST_DB_URL").ok()?;
    let db = Db::connect(&url, PgPoolOptions::new().max_connections(4))
        .await
        .unwrap();
    db.ping().await.unwrap();
    raw("DROP TABLE IF EXISTS orm_items, orm_accounts, schema_migrations")
        .execute(&db)
        .await
        .unwrap();
    db.migrate(MIGRATIONS).await.unwrap();
    db.migrate(MIGRATIONS).await.unwrap();
    Some(db)
}

#[tokio::test]
async fn postgres_crud_transactions_and_error_codes() {
    let Some(db) = connect_test_db().await else {
        return;
    };

    let alice = verify_insert_and_query(&db).await;
    verify_update_constraints_and_tx(&db, &alice).await;

    db.close().await;
}

async fn verify_insert_and_query(db: &Db) -> Account {
    let alice_in = Account {
        id: 0,
        email: "alice@example.com".to_owned(),
        name: "Alice".to_owned(),
        team: Some("core".to_owned()),
        meta: AccountMeta {
            role: "admin".to_owned(),
            tier: 2,
        },
        created_at: Utc::now(),
    };
    let alice = Account::insert(&alice_in).returning(db).await.unwrap();
    assert!(alice.id > 0);
    assert_eq!(alice.email, "alice@example.com");
    assert_eq!(alice.team.as_deref(), Some("core"));
    assert_eq!(alice.meta, alice_in.meta);

    let duplicate = Account::insert(&alice_in).execute(db).await.unwrap_err();
    assert_eq!(duplicate.code(), DB_UNIQUE_VIOLATION);

    let skipped = Account::insert(&alice_in)
        .on_conflict_do_nothing(&[Account::COL.email.name()])
        .returning_optional(db)
        .await
        .unwrap();
    assert!(skipped.is_none());

    let upserted = Account::insert_values()
        .set(Account::COL.email.set("alice@example.com"))
        .set(Account::COL.name.set("Alice"))
        .set(Account::COL.meta.set(Json(&alice_in.meta)))
        .on_conflict_do_update(
            &[Account::COL.email.name()],
            vec![Account::COL.name.set("Alice Upserted")],
        )
        .returning(db)
        .await
        .unwrap();
    assert_eq!(upserted.id, alice.id);
    assert_eq!(upserted.name, "Alice Upserted");

    let bob_in = Account {
        id: 0,
        email: "bob@example.com".to_owned(),
        name: "Bob".to_owned(),
        team: None,
        meta: AccountMeta {
            role: "member".to_owned(),
            tier: 1,
        },
        created_at: Utc::now(),
    };
    let carol_in = Account {
        id: 0,
        email: "carol@example.com".to_owned(),
        name: "Carol".to_owned(),
        team: Some("core".to_owned()),
        meta: AccountMeta {
            role: "member".to_owned(),
            tier: 3,
        },
        created_at: Utc::now(),
    };
    let inserted = Account::insert_many(&[bob_in, carol_in])
        .returning_all(db)
        .await
        .unwrap();
    assert_eq!(inserted.len(), 2);

    let found = Account::find_by_pk(db, alice.id).await.unwrap().unwrap();
    assert_eq!(found.name, "Alice Upserted");

    let missing = Account::select()
        .filter(Account::COL.id.eq(999_999))
        .fetch_one(db)
        .await
        .unwrap_err();
    assert_eq!(missing.code(), DB_NOT_FOUND);

    let count = Account::select()
        .filter(Account::COL.team.eq("core"))
        .count(db)
        .await
        .unwrap();
    assert_eq!(count, 2);

    let has_null_team = Account::select()
        .filter(Account::COL.team.is_null())
        .exists(db)
        .await
        .unwrap();
    assert!(has_null_team);

    let streamed: Vec<Account> = Account::select()
        .order_by(Account::COL.id.asc())
        .fetch_stream(db)
        .try_collect()
        .await
        .unwrap();
    assert_eq!(streamed.len(), 3);

    upserted
}

async fn verify_update_constraints_and_tx(db: &Db, alice: &Account) {
    let updated = Account::update()
        .set(Account::COL.team.set_null())
        .filter(Account::COL.id.eq(alice.id))
        .returning_one(db)
        .await
        .unwrap();
    assert!(updated.team.is_none());

    let check_err = Account::update()
        .set(Account::COL.name.set(""))
        .filter(Account::COL.id.eq(alice.id))
        .execute(db)
        .await
        .unwrap_err();
    assert_eq!(check_err.code(), DB_CHECK_VIOLATION);

    let not_null_err = Account::update()
        .set(Account::COL.name.set_null())
        .filter(Account::COL.id.eq(alice.id))
        .execute(db)
        .await
        .unwrap_err();
    assert_eq!(not_null_err.code(), DB_NOT_NULL_VIOLATION);

    let bad_item = Item {
        account_id: 999_999,
        code: "bad".to_owned(),
        label: "Bad".to_owned(),
    };
    let fk_err = Item::insert(&bad_item).execute(db).await.unwrap_err();
    assert_eq!(fk_err.code(), DB_FOREIGN_KEY_VIOLATION);

    let item = Item {
        account_id: alice.id,
        code: "p1".to_owned(),
        label: "Plan 1".to_owned(),
    };
    Item::insert(&item).execute(db).await.unwrap();
    let loaded_item = Item::find_by_pk(db, (alice.id, "p1".to_owned()))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(loaded_item, item);

    let tx_err = db
        .transaction(async |tx| {
            let locked = Account::select()
                .filter(Account::COL.id.eq(alice.id))
                .for_update()
                .fetch_one(&mut *tx)
                .await?;
            assert_eq!(locked.id, alice.id);
            Account::update()
                .set(Account::COL.name.set("Rolled Back"))
                .filter(Account::COL.id.eq(alice.id))
                .execute(&mut *tx)
                .await?;
            Err::<(), _>(exception!(code = TEST_ERR, "force rollback"))
        })
        .await
        .unwrap_err();
    assert_eq!(tx_err.code(), TEST_ERR);
    let after_rollback = Account::find_by_pk(db, alice.id).await.unwrap().unwrap();
    assert_eq!(after_rollback.name, "Alice Upserted");

    let scalar: i64 = raw("SELECT COUNT(*) FROM orm_items WHERE account_id = $1")
        .bind(alice.id)
        .fetch_scalar(db)
        .await
        .unwrap();
    assert_eq!(scalar, 1);

    assert!(
        Item::delete_by_pk(db, (alice.id, "p1".to_owned()))
            .await
            .unwrap()
    );
    assert!(
        !Item::delete_by_pk(db, (alice.id, "p1".to_owned()))
            .await
            .unwrap()
    );

    let deleted = Account::delete()
        .filter(Account::COL.id.eq(alice.id))
        .returning_optional(db)
        .await
        .unwrap();
    assert!(deleted.is_some());
}
