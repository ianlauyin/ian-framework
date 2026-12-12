use argon2::Argon2;
use argon2::password_hash::PasswordHasher as _;
use argon2::password_hash::PasswordVerifier as _;
use argon2::password_hash::phc::PasswordHash;
use tokio::task;

use crate::exception;
use crate::exception::Exception;
use crate::exception::Severity;
use crate::http::error_code;

pub const PASSWORD_HASH_FAILED: &str = "PASSWORD_HASH_FAILED";
pub const PASSWORD_HASH_INVALID: &str = "PASSWORD_HASH_INVALID";

pub const MIN_PASSWORD_BYTES: usize = 8;
pub const MAX_PASSWORD_BYTES: usize = 256;

pub async fn hash_password(password: &str) -> Result<String, Exception> {
    validate_password(password)?;
    let password = password.to_owned();
    run_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|hash| hash.to_string())
            .map_err(|err| {
                exception!(
                    code = PASSWORD_HASH_FAILED,
                    "password hash failed",
                    source = err
                )
            })
    })
    .await
}

pub async fn verify_password(password: &str, hash: &str) -> Result<bool, Exception> {
    if password.len() > MAX_PASSWORD_BYTES {
        return Err(too_long());
    }
    let password = password.to_owned();
    let hash = hash.to_owned();
    run_blocking(move || {
        let parsed = PasswordHash::new(&hash).map_err(|err| {
            exception!(
                code = PASSWORD_HASH_INVALID,
                "password hash is not valid",
                source = err
            )
        })?;
        Ok(Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok())
    })
    .await
}

pub fn validate_password(password: &str) -> Result<(), Exception> {
    if password.len() < MIN_PASSWORD_BYTES {
        return Err(exception!(
            severity = Severity::Warn,
            code = error_code::VALIDATION_ERROR,
            format!("password must not be shorter than {MIN_PASSWORD_BYTES} bytes"),
        ));
    }
    if password.len() > MAX_PASSWORD_BYTES {
        return Err(too_long());
    }
    let has_letter = password.chars().any(|c| c.is_ascii_alphabetic());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    if !has_letter || !has_digit {
        return Err(exception!(
            severity = Severity::Warn,
            code = error_code::VALIDATION_ERROR,
            "password must mix english letters with digits",
        ));
    }
    Ok(())
}

fn too_long() -> Exception {
    exception!(
        severity = Severity::Warn,
        code = error_code::VALIDATION_ERROR,
        format!("password must not be longer than {MAX_PASSWORD_BYTES} bytes"),
    )
}

async fn run_blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, Exception> + Send + 'static,
) -> Result<T, Exception> {
    task::spawn_blocking(work).await.map_err(|err| {
        exception!(
            code = PASSWORD_HASH_FAILED,
            "password hash task failed",
            source = err
        )
    })?
}

#[cfg(test)]
mod test {
    use super::*;

    #[tokio::test]
    async fn hash_round_trips_and_uses_a_new_salt() {
        let first = hash_password("correct horse 1").await.unwrap();
        let second = hash_password("correct horse 1").await.unwrap();
        assert!(first.starts_with("$argon2id$"));
        assert_ne!(first, second);
        assert!(verify_password("correct horse 1", &first).await.unwrap());
        assert!(!verify_password("wrong horse 1", &first).await.unwrap());
        let error = verify_password("correct horse 1", "not a phc string")
            .await
            .unwrap_err();
        assert_eq!(error.code(), PASSWORD_HASH_INVALID);
        assert_eq!(error.message(), "password hash is not valid");
    }

    #[tokio::test]
    async fn hash_refuses_an_invalid_password() {
        hash_password("short1").await.unwrap_err();
        hash_password("onlyletters").await.unwrap_err();
    }

    #[tokio::test]
    async fn verify_checks_a_password_that_the_rules_refuse() {
        let hash = hash_password("correct horse 1").await.unwrap();
        assert!(!verify_password("short1", &hash).await.unwrap());
        assert!(!verify_password("onlyletters", &hash).await.unwrap());
        let long = format!("{}1", "a".repeat(MAX_PASSWORD_BYTES));
        let error = verify_password(&long, &hash).await.unwrap_err();
        assert_eq!(error.code(), error_code::VALIDATION_ERROR);
        assert_eq!(
            error.message(),
            "password must not be longer than 256 bytes"
        );
    }

    #[test]
    fn validate_accepts_the_length_limits() {
        validate_password("abcdefg1").unwrap();
        validate_password(&format!("{}1", "a".repeat(MAX_PASSWORD_BYTES - 1))).unwrap();
    }

    #[test]
    fn validate_refuses_short_passwords() {
        let error = validate_password("abcdef1").unwrap_err();
        assert_eq!(error.code(), error_code::VALIDATION_ERROR);
        assert_eq!(error.message(), "password must not be shorter than 8 bytes");
    }

    #[test]
    fn validate_refuses_long_passwords() {
        let long = format!("{}1", "a".repeat(MAX_PASSWORD_BYTES));
        let error = validate_password(&long).unwrap_err();
        assert_eq!(error.code(), error_code::VALIDATION_ERROR);
        assert_eq!(
            error.message(),
            "password must not be longer than 256 bytes"
        );
    }

    #[test]
    fn validate_refuses_passwords_without_a_letter_or_a_digit() {
        for password in ["12345678", "abcdefgh", "密码密码密码1"] {
            let error = validate_password(password).unwrap_err();
            assert_eq!(error.code(), error_code::VALIDATION_ERROR);
            assert_eq!(
                error.message(),
                "password must mix english letters with digits"
            );
        }
    }
}
