pub fn is_token68(token: &str) -> bool {
    let body = token.trim_end_matches('=');
    !body.is_empty()
        && body
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-._~+/".contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_token68_text_is_accepted() {
        assert!(is_token68("aZ09-._~+/=="));
        assert!(is_token68("a"));
        for token in ["", "===", "a=b", "a b", "key!value", " a", "a\tb"] {
            assert!(!is_token68(token), "{token:?}");
        }
    }
}
