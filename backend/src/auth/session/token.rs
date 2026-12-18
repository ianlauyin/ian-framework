use crate::app_error;
use crate::app_error::AppError;

pub const RANDOM_SOURCE_FAILED: &str = "RANDOM_SOURCE_FAILED";

pub fn generate_session_token() -> Result<String, AppError> {
    let mut bytes = [0_u8; 32];
    getrandom::fill(&mut bytes).map_err(|err| {
        app_error!(
            code = RANDOM_SOURCE_FAILED,
            "os random source failed",
            source = err
        )
    })?;
    Ok(hex::encode(bytes))
}

pub fn is_session_token(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn token_is_64_lowercase_hex_characters() {
        let token = generate_session_token().unwrap();
        assert_eq!(token.len(), 64);
        assert!(
            token
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
        );
        assert_ne!(token, generate_session_token().unwrap());
    }

    #[test]
    fn accepts_only_the_token_shape() {
        assert!(is_session_token(&"a1".repeat(32)));
        assert!(!is_session_token(&"a1".repeat(31)));
        assert!(!is_session_token(&"A1".repeat(32)));
        assert!(!is_session_token(&"g1".repeat(32)));
        assert!(!is_session_token(""));
    }
}
