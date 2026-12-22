use std::env;
use std::ffi::OsStr;
use std::sync::Mutex;
use std::sync::PoisonError;

use tokio::runtime::Builder;

use ian_framework_rs::config::*;

const A: &str = "MY_APP_CONFIG_A";
const B: &str = "MY_APP_CONFIG_B";
const C: &str = "MY_APP_CONFIG_C";

#[derive(Config, Debug, PartialEq)]
struct TestConfig {
    #[config(env = "MY_APP_CONFIG_A")]
    a: String,
    #[config(env = "MY_APP_CONFIG_B")]
    b: String,
    #[config(env = "MY_APP_CONFIG_C")]
    c: Option<String>,
}

#[cfg(feature = "gcp")]
const SECRET: &str = "MY_APP_CONFIG_SECRET";
#[cfg(feature = "gcp")]
const PROJECT: &str = "GOOGLE_CLOUD_PROJECT";

#[cfg(feature = "gcp")]
#[derive(Config, Debug, PartialEq)]
struct SecretConfig {
    #[config(secret = "MY_APP_CONFIG_SECRET")]
    key: String,
    #[config(env = "MY_APP_CONFIG_A")]
    a: String,
}

#[cfg(feature = "gcp")]
#[derive(Config)]
struct _SecretConfig {
    #[config(secret = "MY_APP_CONFIG_OPTIONAL_SECRET")]
    _optional_key: Option<String>,
}

fn with_vars<T>(vars: &[(&str, Option<&OsStr>)], read: impl FnOnce() -> T) -> T {
    static LOCK: Mutex<()> = Mutex::new(());
    let _guard = LOCK.lock().unwrap_or_else(PoisonError::into_inner);
    let previous: Vec<_> = vars
        .iter()
        .map(|(name, _)| (*name, env::var_os(name)))
        .collect();
    for (name, value) in vars {
        set_or_remove(name, *value);
    }
    let result = read();
    for (name, value) in &previous {
        set_or_remove(name, value.as_deref());
    }
    result
}

fn set_or_remove(name: &str, value: Option<&OsStr>) {
    unsafe {
        match value {
            Some(value) => env::set_var(name, value),
            None => env::remove_var(name),
        }
    }
}

fn load(a: Option<&str>, b: Option<&str>) -> (Option<TestConfig>, Vec<String>) {
    load_with(a, b, None)
}

fn load_with(
    a: Option<&str>,
    b: Option<&str>,
    c: Option<&str>,
) -> (Option<TestConfig>, Vec<String>) {
    let vars = [
        (A, a.map(OsStr::new)),
        (B, b.map(OsStr::new)),
        (C, c.map(OsStr::new)),
    ];
    with_vars(&vars, || {
        Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(async {
                let mut errors = Vec::new();
                let config = TestConfig::load(&mut errors).await;
                let messages = errors.iter().map(|err| err.message().to_owned()).collect();
                (config, messages)
            })
    })
}

#[test]
fn load_gives_each_field_from_its_env_var() {
    let (config, errors) = load(Some(" one "), Some("two"));
    let expected = TestConfig {
        a: "one".to_owned(),
        b: "two".to_owned(),
        c: None,
    };
    assert_eq!(config, Some(expected));
    assert!(errors.is_empty());
}

#[test]
fn an_optional_field_is_none_when_missing_or_blank() {
    for (value, expected) in [(None, None), (Some(" "), None), (Some(" c "), Some("c"))] {
        let (config, errors) = load_with(Some("one"), Some("two"), value);
        assert_eq!(config.unwrap().c.as_deref(), expected);
        assert!(errors.is_empty());
    }
}

#[test]
fn load_gives_an_error_for_each_missing_field() {
    let (config, errors) = load(None, Some(" "));
    assert_eq!(config, None);
    assert_eq!(
        errors,
        [format!("{A} is required"), format!("{B} is required")]
    );
}

#[test]
fn load_config_gives_none_for_a_config_that_is_not_valid() {
    let vars = [(A, None), (B, Some(OsStr::new("two")))];
    let config = with_vars(&vars, || {
        Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(load_config::<TestConfig>())
    });
    assert_eq!(config, None);
}

#[cfg(feature = "gcp")]
fn load_secret(
    project: Option<&str>,
    secret: Option<&str>,
    a: Option<&str>,
) -> (Option<SecretConfig>, Vec<String>) {
    let vars = [
        (PROJECT, project.map(OsStr::new)),
        (SECRET, secret.map(OsStr::new)),
        (A, a.map(OsStr::new)),
    ];
    with_vars(&vars, || {
        Builder::new_current_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                let mut errors = Vec::new();
                let config = SecretConfig::load(&mut errors).await;
                let messages = errors.iter().map(|err| err.message().to_owned()).collect();
                (config, messages)
            })
    })
}

#[cfg(feature = "gcp")]
#[test]
fn a_secret_field_falls_back_to_the_env_var_when_secret_manager_fails() {
    let (config, errors) = load_secret(
        Some("ian-framework-missing-project"),
        Some(" from-env "),
        Some("one"),
    );
    let expected = SecretConfig {
        key: "from-env".to_owned(),
        a: "one".to_owned(),
    };
    assert_eq!(config, Some(expected));
    assert!(errors.is_empty());
}

#[cfg(feature = "gcp")]
#[test]
fn a_secret_field_is_required_when_secret_manager_fails_and_the_env_var_is_missing() {
    let (config, errors) = load_secret(Some("ian-framework-missing-project"), None, Some("one"));
    assert_eq!(config, None);
    assert_eq!(errors, [format!("{SECRET} is required")]);
}
