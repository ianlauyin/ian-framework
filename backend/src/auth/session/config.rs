use crate::app_error;
use crate::app_error::AppError;

pub const SESSION_CONFIG_INVALID: &str = "SESSION_CONFIG_INVALID";

pub const MAX_TTL_SECS: u64 = 400 * 24 * 60 * 60;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionConfig {
    pub redis_key_prefix: String,
    pub cookie_name: String,
    pub idle_ttl_secs: u64,
    pub absolute_ttl_secs: u64,
    pub max_sessions_per_subject: usize,
}

impl SessionConfig {
    pub fn validate(&self) -> Result<(), AppError> {
        if self.idle_ttl_secs == 0 {
            return Err(app_error!(
                code = SESSION_CONFIG_INVALID,
                "session ttl is zero"
            ));
        }
        if self.idle_ttl_secs > MAX_TTL_SECS {
            return Err(app_error!(
                code = SESSION_CONFIG_INVALID,
                "session ttl is more than 400 days"
            ));
        }
        if self.absolute_ttl_secs < self.idle_ttl_secs {
            return Err(app_error!(
                code = SESSION_CONFIG_INVALID,
                "session absolute ttl is less than the session ttl"
            ));
        }
        if self.max_sessions_per_subject == 0 {
            return Err(app_error!(
                code = SESSION_CONFIG_INVALID,
                "session max sessions per subject is zero"
            ));
        }
        if !is_cookie_name(&self.cookie_name) {
            return Err(app_error!(
                code = SESSION_CONFIG_INVALID,
                "session cookie name is not valid"
            ));
        }
        Ok(())
    }
}

impl Default for SessionConfig {
    fn default() -> Self {
        Self {
            redis_key_prefix: "session:".to_owned(),
            cookie_name: "session".to_owned(),
            idle_ttl_secs: 30 * 60,
            absolute_ttl_secs: 30 * 24 * 60 * 60,
            max_sessions_per_subject: 100,
        }
    }
}

fn is_cookie_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|byte| byte.is_ascii_graphic() && !b"()<>@,;:\\\"/[]?={}".contains(&byte))
}

#[cfg(test)]
mod test {
    use super::*;

    fn config_with(change: impl FnOnce(&mut SessionConfig)) -> SessionConfig {
        let mut config = SessionConfig::default();
        change(&mut config);
        config
    }

    #[test]
    fn a_config_out_of_range_is_refused() {
        SessionConfig::default().validate().unwrap();
        let bad = [
            config_with(|config| config.idle_ttl_secs = 0),
            config_with(|config| config.idle_ttl_secs = MAX_TTL_SECS + 1),
            config_with(|config| config.absolute_ttl_secs = 0),
            config_with(|config| config.absolute_ttl_secs = config.idle_ttl_secs - 1),
            config_with(|config| config.max_sessions_per_subject = 0),
            config_with(|config| config.idle_ttl_secs = u64::MAX),
            config_with(|config| config.cookie_name = String::new()),
            config_with(|config| config.cookie_name = "a b".to_owned()),
            config_with(|config| config.cookie_name = "a;b".to_owned()),
            config_with(|config| config.cookie_name = "a=b".to_owned()),
            config_with(|config| config.cookie_name = "séance".to_owned()),
        ];
        for config in bad {
            let err = config.validate().unwrap_err();
            assert_eq!(err.code(), "SESSION_CONFIG_INVALID");
        }
        let edge = config_with(|config| {
            config.idle_ttl_secs = MAX_TTL_SECS;
            config.absolute_ttl_secs = MAX_TTL_SECS;
            config.cookie_name = "__Host-sid".to_owned();
        });
        edge.validate().unwrap();
    }
}
