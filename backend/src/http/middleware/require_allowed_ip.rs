use std::net::IpAddr;
use std::sync::Arc;

use axum::extract::Request;
use axum::extract::State;
use axum::middleware::Next;
use axum::response::IntoResponse as _;
use axum::response::Response;

use crate::app_error;
use crate::app_error::AppError;
use crate::http::error_response;
use crate::http::headers::cloudflare_client_ip;

pub const ALLOWED_IPS_INVALID: &str = "ALLOWED_IPS_INVALID";

#[derive(Clone, Debug)]
pub struct AllowedIps(Arc<[IpRange]>);

impl AllowedIps {
    pub fn new(ips: impl IntoIterator<Item = impl AsRef<str>>) -> Result<Self, AppError> {
        let ranges = ips
            .into_iter()
            .map(|ip| IpRange::parse(ip.as_ref().trim()))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self(ranges.into()))
    }

    fn contains(&self, addr: IpAddr) -> bool {
        self.0.iter().any(|range| range.contains(addr))
    }
}

pub async fn require_allowed_ip(
    State(allowed): State<AllowedIps>,
    request: Request,
    next: Next,
) -> Response {
    let ip = cloudflare_client_ip(request.headers());
    let allowed = ip
        .and_then(|value| value.parse::<IpAddr>().ok())
        .is_some_and(|addr| allowed.contains(addr));
    if !allowed {
        return app_error!(code = error_response::FORBIDDEN, "ip not allowed").into_response();
    }
    next.run(request).await
}

#[derive(Clone, Copy, Debug)]
struct IpRange {
    v4: bool,
    network: u128,
    host: u128,
}

impl IpRange {
    fn parse(text: &str) -> Result<Self, AppError> {
        let (addr, prefix) = match text.split_once('/') {
            Some((addr, prefix)) => (addr, Some(prefix)),
            None => (text, None),
        };
        let addr = addr.parse::<IpAddr>().map_err(|err| {
            app_error!(
                code = ALLOWED_IPS_INVALID,
                "allowed ip is not an IP address",
                source = err
            )
        })?;
        let (v4, value, bits) = ip_address_bits(addr);
        let prefix = match prefix {
            None => bits,
            Some(p) => p
                .parse::<u32>()
                .ok()
                .filter(|n| p.bytes().all(|b| b.is_ascii_digit()) && *n <= bits)
                .ok_or_else(|| {
                    app_error!(
                        code = ALLOWED_IPS_INVALID,
                        "allowed ip range prefix is invalid"
                    )
                })?,
        };
        let host = (u128::MAX >> (128 - bits)).checked_shr(prefix).unwrap_or(0);
        if value & host != 0 {
            return Err(app_error!(
                code = ALLOWED_IPS_INVALID,
                "allowed ip range has host bits set"
            ));
        }
        Ok(Self {
            v4,
            network: value,
            host,
        })
    }

    fn contains(&self, addr: IpAddr) -> bool {
        let (v4, value, _) = ip_address_bits(addr);
        v4 == self.v4 && value & !self.host == self.network
    }
}

fn ip_address_bits(addr: IpAddr) -> (bool, u128, u32) {
    match addr {
        IpAddr::V4(a) => (true, u128::from(u32::from(a)), 32),
        IpAddr::V6(a) => (false, u128::from(a), 128),
    }
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::Router;
    use axum::body::Body;
    use axum::body::to_bytes;
    use axum::http::StatusCode;
    use axum::middleware::from_fn_with_state;
    use axum::routing::any;
    use tower::ServiceExt as _;

    #[test]
    fn new_rejects_an_invalid_ip() {
        let err = AllowedIps::new(["192.0.2.1", "not-an-ip"]).unwrap_err();
        assert_eq!(err.code(), ALLOWED_IPS_INVALID);
    }

    #[test]
    fn new_rejects_an_invalid_range() {
        for range in [
            "192.0.2.0/33",
            "2001:db8::/129",
            "192.0.2.0/",
            "192.0.2.0/+24",
            "192.0.2.0/abc",
            "192.0.2.1/24",
            "not-an-ip/24",
        ] {
            let err = AllowedIps::new([range]).unwrap_err();
            assert_eq!(err.code(), ALLOWED_IPS_INVALID, "{range}");
        }
    }

    fn router(ips: &[&str]) -> Router {
        Router::new()
            .fallback(any(|| async { StatusCode::NO_CONTENT }))
            .layer(from_fn_with_state(
                AllowedIps::new(ips.iter().copied()).unwrap(),
                require_allowed_ip,
            ))
    }

    fn request(ip: Option<&str>) -> Request {
        let mut request = Request::builder().uri("/any");
        if let Some(ip) = ip {
            request = request.header("cf-connecting-ip", ip);
        }
        request.body(Body::empty()).unwrap()
    }

    #[tokio::test]
    async fn passes_a_request_from_an_allowed_ip() {
        let response = router(&["192.0.2.1", "198.51.100.1"])
            .oneshot(request(Some("192.0.2.1")))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
    }

    #[tokio::test]
    async fn rejects_a_missing_or_disallowed_ip_with_403() {
        let router = router(&["192.0.2.1"]);
        for ip in [None, Some("198.51.100.1"), Some("not-an-ip"), Some("")] {
            let response = router.clone().oneshot(request(ip)).await.unwrap();
            assert_eq!(response.status(), StatusCode::FORBIDDEN);
        }
    }

    #[tokio::test]
    async fn rejects_every_request_when_the_set_is_empty() {
        let response = router(&[])
            .oneshot(request(Some("192.0.2.1")))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn the_rejection_body_is_json() {
        let response = router(&["192.0.2.1"]).oneshot(request(None)).await.unwrap();
        let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        assert_eq!(body, r#"{"message":"ip not allowed"}"#);
    }

    #[tokio::test]
    async fn passes_a_request_from_an_ip_in_an_allowed_range() {
        let router = router(&["192.0.2.0/24", "2001:db8::/32"]);
        for ip in [
            "192.0.2.0",
            "192.0.2.255",
            "2001:db8::1",
            "2001:db8:ffff::1",
        ] {
            let response = router.clone().oneshot(request(Some(ip))).await.unwrap();
            assert_eq!(response.status(), StatusCode::NO_CONTENT, "{ip}");
        }
    }

    #[tokio::test]
    async fn rejects_a_request_from_an_ip_outside_the_allowed_range() {
        let router = router(&["192.0.2.0/24", "2001:db8::/32"]);
        for ip in [
            "192.0.3.0",
            "198.51.100.1",
            "2001:db9::1",
            "::ffff:192.0.2.1",
        ] {
            let response = router.clone().oneshot(request(Some(ip))).await.unwrap();
            assert_eq!(response.status(), StatusCode::FORBIDDEN, "{ip}");
        }
    }

    #[tokio::test]
    async fn a_zero_prefix_allows_every_ip_of_that_family() {
        let router = router(&["0.0.0.0/0"]);
        let response = router
            .clone()
            .oneshot(request(Some("203.0.113.9")))
            .await
            .unwrap();
        assert_eq!(response.status(), StatusCode::NO_CONTENT);
        let response = router.oneshot(request(Some("2001:db8::1"))).await.unwrap();
        assert_eq!(response.status(), StatusCode::FORBIDDEN);
    }
}
