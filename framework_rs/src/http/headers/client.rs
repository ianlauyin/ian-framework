use std::net::IpAddr;

use axum::http::HeaderMap;

pub fn client_ip(headers: &HeaderMap) -> Option<&str> {
    header_text(headers, "cf-connecting-ip").filter(|value| value.parse::<IpAddr>().is_ok())
}

pub fn user_agent(headers: &HeaderMap) -> Option<&str> {
    header_text(headers, "user-agent")
}

pub fn header_text<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    let value = headers.get(name)?.to_str().ok()?.trim();
    if value.is_empty() { None } else { Some(value) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::extract::Request;

    #[test]
    fn a_header_that_is_not_an_ip_gives_no_ip() {
        let request = Request::builder()
            .header("cf-connecting-ip", "not an ip")
            .header("x-forwarded-for", "203.0.113.8")
            .header("x-real-ip", "203.0.113.5")
            .body(Body::empty())
            .unwrap();
        assert_eq!(client_ip(request.headers()), None);
    }
}
