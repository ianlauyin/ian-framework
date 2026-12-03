use std::env;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::time::sleep;

use ian_framework_rs::redis;
use ian_framework_rs::redis::{
    ConnectionManagerConfig, REDIS_COMMAND_FAILED, REDIS_URL_INVALID, REDIS_VALUE_INVALID, Redis,
    parse_url, script,
};

#[expect(clippy::print_stderr, reason = "a skipped test tells why")]
pub(crate) async fn connection() -> Option<Redis> {
    let url = env::var("REDIS_URL").unwrap_or_else(|_| "redis://127.0.0.1:6379".into());
    let config = ConnectionManagerConfig::new()
        .set_connection_timeout(Some(Duration::from_secs(2)))
        .set_response_timeout(Some(Duration::from_secs(5)))
        .set_number_of_retries(2);
    match Redis::connect(&url, config).await {
        Ok(redis) => Some(redis),
        Err(err) => {
            eprintln!("skipping redis test: {err}");
            None
        }
    }
}

async fn get_string(redis: &Redis, key: &str) -> Option<String> {
    redis::get!(redis, key).await.unwrap()
}

async fn statuses(redis: &Redis, key: &str) -> Vec<Status> {
    redis::members!(redis, key).await.unwrap()
}

fn random_key() -> String {
    let mut bytes = [0_u8; 8];
    getrandom::fill(&mut bytes).unwrap();
    format!("my-app-test:{}", hex::encode(bytes))
}

#[test]
fn a_tls_url_is_accepted() {
    parse_url("rediss://default:secret@redis.example.com:6379").unwrap();
}

#[test]
fn a_url_that_is_not_redis_is_refused() {
    let err = parse_url("postgres://default:secret@example.com").unwrap_err();
    assert_eq!(err.code(), REDIS_URL_INVALID);
    assert!(!err.to_string().contains("secret"));
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct Rate {
    currency: String,
    value: f64,
}

#[derive(Debug, PartialEq, Serialize, Deserialize)]
enum Status {
    Pending,
    Done { code: u32 },
}

#[tokio::test]
async fn set_get_and_delete_a_key() {
    let Some(redis) = connection().await else {
        return;
    };
    let key = random_key();
    assert_eq!(get_string(&redis, &key).await, None);
    redis::set!(&redis, &key, "one").await.unwrap();
    assert_eq!(
        redis::get!(&redis, &key).await.unwrap(),
        Some("one".to_owned())
    );
    redis::set!(&redis, &key, &2).await.unwrap();
    assert_eq!(redis::get!(&redis, &key).await.unwrap(), Some(2));
    assert!(redis::delete!(&redis, &key).await.unwrap());
    assert!(!redis::delete!(&redis, &key).await.unwrap());
    assert_eq!(redis::get!(&redis, &key).await.unwrap(), None::<i64>);
}

#[tokio::test]
async fn a_vec_a_struct_and_an_enum_come_back_the_same() {
    let Some(redis) = connection().await else {
        return;
    };
    let key = random_key();
    let rates = vec![
        Rate {
            currency: "HKD".to_owned(),
            value: 7.8,
        },
        Rate {
            currency: "JPY".to_owned(),
            value: 150.5,
        },
    ];
    redis::set!(&redis, &key, &rates).await.unwrap();
    assert_eq!(redis::get!(&redis, &key).await.unwrap(), Some(rates));
    redis::set!(&redis, &key, &Status::Pending).await.unwrap();
    assert_eq!(
        redis::get!(&redis, &key).await.unwrap(),
        Some(Status::Pending)
    );
    let done = Status::Done { code: 7 };
    redis::set!(&redis, &key, &done).await.unwrap();
    assert_eq!(redis::get!(&redis, &key).await.unwrap(), Some(done));
    redis::delete!(&redis, &key).await.unwrap();
}

#[tokio::test]
async fn a_key_with_a_ttl_expires() {
    let Some(redis) = connection().await else {
        return;
    };
    let key = random_key();
    redis::set!(&redis, &key, "one", ttl = Duration::from_millis(50))
        .await
        .unwrap();
    assert_eq!(
        redis::get!(&redis, &key).await.unwrap(),
        Some("one".to_owned())
    );
    sleep(Duration::from_millis(100)).await;
    assert_eq!(get_string(&redis, &key).await, None);
}

#[tokio::test]
async fn a_value_of_the_wrong_type_is_not_valid() {
    let Some(redis) = connection().await else {
        return;
    };
    let key = random_key();
    redis::set!(&redis, &key, "one").await.unwrap();
    let err = redis::get!(&redis, &key)
        .await
        .map(|_: Option<i64>| ())
        .unwrap_err();
    assert_eq!(err.code(), REDIS_VALUE_INVALID);
    redis::delete!(&redis, &key).await.unwrap();
}

const ADD_SCRIPT: &str = "
local total = redis.call('INCRBY', KEYS[1], ARGV[1])
redis.call('PEXPIRE', KEYS[1], ARGV[2])
return {total, ARGV[3]}
";

#[tokio::test]
async fn a_script_gets_its_keys_and_args_and_returns_a_value() {
    let Some(redis) = connection().await else {
        return;
    };
    let key = random_key();
    for expected in [3, 6] {
        let (total, label): (i64, String) = script(ADD_SCRIPT)
            .key(&key)
            .arg(3)
            .arg(60_000)
            .arg("a label")
            .invoke(&redis)
            .await
            .unwrap();
        assert_eq!((total, label.as_str()), (expected, "a label"));
    }
    assert_eq!(redis::get!(&redis, &key).await.unwrap(), Some(6));
    redis::delete!(&redis, &key).await.unwrap();
}

#[tokio::test]
async fn a_script_that_fails_is_a_command_failure() {
    let Some(redis) = connection().await else {
        return;
    };
    let err = script("return redis.call('NO_SUCH_COMMAND')")
        .invoke::<()>(&redis)
        .await
        .unwrap_err();
    assert_eq!(err.code(), REDIS_COMMAND_FAILED);
}

#[tokio::test]
async fn a_set_holds_each_member_one_time() {
    let Some(redis) = connection().await else {
        return;
    };
    let key = random_key();
    assert!(statuses(&redis, &key).await.is_empty());
    let done = Status::Done { code: 7 };
    assert!(redis::add!(&redis, &key, &Status::Pending).await.unwrap());
    assert!(redis::add!(&redis, &key, &done).await.unwrap());
    assert!(!redis::add!(&redis, &key, &done).await.unwrap());
    assert!(redis::contains!(&redis, &key, &done).await.unwrap());
    assert!(
        !redis::contains!(&redis, &key, &Status::Done { code: 8 })
            .await
            .unwrap()
    );
    let members: Vec<Status> = redis::members!(&redis, &key).await.unwrap();
    assert_eq!(members.len(), 2);
    assert!(members.contains(&Status::Pending) && members.contains(&done));
    assert!(redis::remove!(&redis, &key, &done).await.unwrap());
    assert!(!redis::remove!(&redis, &key, &done).await.unwrap());
    assert_eq!(statuses(&redis, &key).await, [Status::Pending]);
    assert!(redis::delete!(&redis, &key).await.unwrap());
}
