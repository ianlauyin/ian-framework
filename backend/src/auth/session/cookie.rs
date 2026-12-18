use axum::http::HeaderMap;

use crate::auth::session::token;
use crate::http::headers::read_cookie;

const ATTRIBUTES: &str = "HttpOnly; Secure; SameSite=Lax; Path=/";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionCookie {
    name: String,
    ttl_secs: u64,
}

impl SessionCookie {
    pub fn new(name: impl Into<String>, ttl_secs: u64) -> Self {
        Self {
            name: name.into(),
            ttl_secs,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn read<'a>(&self, headers: &'a HeaderMap) -> Option<&'a str> {
        read_cookie(headers, &self.name).filter(|value| token::is_session_token(value))
    }

    pub fn set_cookie_header_value(&self, token: &str) -> String {
        format!(
            "{}={token}; {ATTRIBUTES}; Max-Age={}",
            self.name, self.ttl_secs
        )
    }

    pub fn clear_cookie_header_value(&self) -> String {
        format!("{}=; {ATTRIBUTES}; Max-Age=0", self.name)
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::http::header::COOKIE;

    fn headers(cookie: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(COOKIE, cookie.parse().unwrap());
        headers
    }

    #[test]
    fn set_and_clear_share_the_attributes() {
        let cookie = SessionCookie::new("sid", 3600);
        assert_eq!(cookie.name(), "sid");
        assert_eq!(
            cookie.set_cookie_header_value("abc"),
            "sid=abc; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=3600"
        );
        assert_eq!(
            cookie.clear_cookie_header_value(),
            "sid=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0"
        );
    }

    #[test]
    fn read_gives_only_a_token_of_the_named_cookie() {
        let cookie = SessionCookie::new("sid", 3600);
        let token = "a".repeat(64);
        assert_eq!(
            cookie.read(&headers(&format!("theme=dark; sid={token}"))),
            Some(token.as_str())
        );
        assert_eq!(cookie.read(&headers(&format!("other={token}"))), None);
        assert_eq!(cookie.read(&headers("sid=missing")), None);
        assert_eq!(cookie.read(&HeaderMap::new()), None);
    }
}
