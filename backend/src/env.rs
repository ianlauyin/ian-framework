use std::env;

use crate::app_error;
use crate::app_error::AppError;

pub const ENV_MISSING: &str = "ENV_MISSING";
pub const ENV_NOT_UNICODE: &str = "ENV_NOT_UNICODE";

pub fn read_optional(name: &str) -> Result<Option<String>, AppError> {
    match env::var(name) {
        Ok(value) if !value.trim().is_empty() => Ok(Some(value.trim().to_owned())),
        Ok(_) | Err(env::VarError::NotPresent) => Ok(None),
        Err(env::VarError::NotUnicode(_)) => Err(app_error!(
            code = ENV_NOT_UNICODE,
            format!("{name} is not valid unicode"),
        )),
    }
}

pub fn read_required(name: &str) -> Result<String, AppError> {
    read_optional(name)?
        .ok_or_else(|| app_error!(code = ENV_MISSING, format!("{name} is required")))
}

#[cfg(test)]
mod test {
    use super::*;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt as _;
    use std::sync::Mutex;
    use std::sync::MutexGuard;
    use std::sync::PoisonError;

    const OPTIONAL_NAME: &str = "MY_APP_OPTIONAL";

    fn env_lock() -> MutexGuard<'static, ()> {
        static LOCK: Mutex<()> = Mutex::new(());
        LOCK.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn not_unicode() -> &'static OsStr {
        OsStr::from_bytes(&[0x66, 0x6f, 0x80])
    }

    fn with_var<T>(name: &str, value: Option<&OsStr>, read: impl FnOnce() -> T) -> T {
        with_vars(&[(name, value)], read)
    }

    fn with_vars<T>(vars: &[(&str, Option<&OsStr>)], read: impl FnOnce() -> T) -> T {
        let _guard = env_lock();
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

    fn optional_fixture(value: Option<&str>) -> Result<Option<String>, AppError> {
        with_var(OPTIONAL_NAME, value.map(OsStr::new), || {
            read_optional(OPTIONAL_NAME)
        })
    }

    #[test]
    fn optional_gives_the_trimmed_env_var() {
        assert_eq!(
            optional_fixture(Some(" value \n")).unwrap().as_deref(),
            Some("value")
        );
    }

    #[test]
    fn optional_gives_none_for_an_absent_or_blank_var() {
        assert_eq!(optional_fixture(None).unwrap(), None);
        assert_eq!(optional_fixture(Some("")).unwrap(), None);
        assert_eq!(optional_fixture(Some(" \t")).unwrap(), None);
    }

    #[test]
    fn optional_rejects_a_value_that_is_not_unicode() {
        let error = with_var(OPTIONAL_NAME, Some(not_unicode()), || {
            read_optional(OPTIONAL_NAME)
        })
        .unwrap_err();
        assert_eq!(error.code(), "ENV_NOT_UNICODE");
        assert_eq!(
            error.message(),
            format!("{OPTIONAL_NAME} is not valid unicode")
        );
    }

    const REQUIRED_NAME: &str = "MY_APP_REQUIRED";

    fn required_fixture(value: Option<&str>) -> Result<String, AppError> {
        with_var(REQUIRED_NAME, value.map(OsStr::new), || {
            read_required(REQUIRED_NAME)
        })
    }

    #[test]
    fn required_gives_the_trimmed_value() {
        assert_eq!(required_fixture(Some("value")).unwrap(), "value");
        assert_eq!(required_fixture(Some("  value \n")).unwrap(), "value");
    }

    #[test]
    fn required_rejects_an_absent_or_blank_var() {
        for value in [None, Some(""), Some(" \t")] {
            let error = required_fixture(value).unwrap_err();
            assert_eq!(error.code(), "ENV_MISSING");
            assert_eq!(error.message(), format!("{REQUIRED_NAME} is required"));
        }
    }

    #[test]
    fn required_rejects_a_value_that_is_not_unicode() {
        let error = with_var(REQUIRED_NAME, Some(not_unicode()), || {
            read_required(REQUIRED_NAME)
        })
        .unwrap_err();
        assert_eq!(error.code(), "ENV_NOT_UNICODE");
        assert!(error.message().contains(REQUIRED_NAME));
    }
}
