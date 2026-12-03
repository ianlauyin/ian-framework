use std::ffi::OsStr;

use tokio::runtime::Builder;

use ian_framework_rs::config::*;

use crate::env::with_vars;

const A: &str = "MY_APP_CONFIG_A";
const B: &str = "MY_APP_CONFIG_B";

#[derive(Config, Debug, PartialEq)]
struct TestConfig {
    #[config(env = "MY_APP_CONFIG_A")]
    a: String,
    #[config(env = "MY_APP_CONFIG_B")]
    b: String,
}

#[cfg(feature = "gcp")]
#[derive(Config)]
struct _SecretConfig {
    #[config(secret = "MY_APP_CONFIG_SECRET")]
    _key: String,
    #[config(env = "MY_APP_CONFIG_A")]
    _a: String,
}

fn load(a: Option<&str>, b: Option<&str>) -> (Option<TestConfig>, Vec<String>) {
    let vars = [(A, a.map(OsStr::new)), (B, b.map(OsStr::new))];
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
    };
    assert_eq!(config, Some(expected));
    assert!(errors.is_empty());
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
