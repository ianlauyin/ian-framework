use std::net::{IpAddr, Ipv4Addr};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::{Body, to_bytes};
use axum::extract::Request;
use axum::http::{StatusCode, header};
use axum::middleware::from_fn_with_state;
use axum::response::Response;
use axum::routing::get;
use tower::ServiceExt as _;

use ian_framework_rs::http::middleware::rate_limit::*;
use ian_framework_rs::mutex;

const PRUNE_AT: usize = 100;

fn limiter(capacity: u32, refill_per_sec: f64) -> RateLimiter {
    RateLimiter::new(capacity, refill_per_sec, PRUNE_AT).unwrap()
}

fn key(index: usize) -> IpAddr {
    IpAddr::V4(Ipv4Addr::from(index as u32))
}

#[test]
fn an_ipv6_network_shares_one_key() {
    assert_eq!(
        limit_key("2001:db8:1:2:aaaa::1"),
        limit_key("2001:db8:1:2:bbbb::2")
    );
    assert_ne!(limit_key("2001:db8:1:2::1"), limit_key("2001:db8:1:3::1"));
    assert_eq!(limit_key("192.0.2.1"), "192.0.2.1".parse().ok());
    assert_eq!(limit_key(""), None);
}

#[test]
fn allows_the_capacity_then_refuses() {
    let limiter = limiter(2, 1.0);
    let now = Instant::now();
    limiter.check(Some(key(1)), now).unwrap();
    limiter.check(Some(key(1)), now).unwrap();
    assert!(limiter.check(Some(key(1)), now).is_err());
}

#[test]
fn keeps_each_key_apart() {
    let limiter = limiter(1, 1.0);
    let now = Instant::now();
    limiter.check(Some(key(1)), now).unwrap();
    assert!(limiter.check(Some(key(1)), now).is_err());
    limiter.check(Some(key(2)), now).unwrap();
}

#[test]
fn refills_with_time_and_reports_the_wait() {
    let limiter = limiter(1, 0.5);
    let now = Instant::now();
    limiter.check(Some(key(1)), now).unwrap();
    let err = limiter.check(Some(key(1)), now).unwrap_err();
    assert_eq!(err.code(), "TOO_MANY_REQUESTS");
    assert_eq!(
        limiter.retry_after(Some(key(1)), now),
        Duration::from_secs(2)
    );
    assert!(
        limiter
            .check(Some(key(1)), now + Duration::from_secs(1))
            .is_err()
    );
    limiter
        .check(Some(key(1)), now + Duration::from_secs(3))
        .unwrap();
}

#[test]
fn a_zero_refill_never_recovers() {
    let limiter = limiter(1, 0.0);
    let now = Instant::now();
    limiter.check(Some(key(1)), now).unwrap();
    assert_eq!(limiter.retry_after(Some(key(1)), now), UNKNOWN_WAIT);
    assert!(
        limiter
            .check(Some(key(1)), now + Duration::from_hours(24))
            .is_err()
    );
}

#[test]
fn a_negative_refill_never_recovers() {
    let limiter = limiter(1, -1.0);
    let now = Instant::now();
    limiter.check(Some(key(1)), now).unwrap();
    assert_eq!(limiter.retry_after(Some(key(1)), now), UNKNOWN_WAIT);
}

#[test]
fn prunes_full_buckets_when_the_map_is_large() {
    let limiter = limiter(2, 1.0);
    let now = Instant::now();
    for index in 0..PRUNE_AT {
        limiter.check(Some(key(index)), now).unwrap();
    }
    let later = now + Duration::from_secs(10);
    limiter.check(None, later).unwrap();
    assert_eq!(mutex::lock(&limiter.buckets).len(), 1);
}

#[test]
fn evicts_the_oldest_buckets_when_no_bucket_is_full() {
    let limiter = limiter(2, 0.001);
    let now = Instant::now();
    for index in 0..PRUNE_AT {
        let at = now + Duration::from_millis(index as u64);
        limiter.check(Some(key(index)), at).unwrap();
    }
    let at = now + Duration::from_millis(PRUNE_AT as u64);
    limiter.check(None, at).unwrap();
    let evict_count = limiter.evict_count();
    let buckets = mutex::lock(&limiter.buckets);
    assert_eq!(buckets.len(), PRUNE_AT - evict_count + 1);
    assert!(!buckets.contains_key(&Some(key(0))));
    assert!(!buckets.contains_key(&Some(key(evict_count - 1))));
    assert!(buckets.contains_key(&Some(key(evict_count))));
    assert!(buckets.contains_key(&None));
}

#[test]
fn evict_count_is_a_tenth_of_prune_at_and_at_least_one() {
    assert_eq!(
        RateLimiter::new(1, 1.0, 10_000).unwrap().evict_count(),
        1_000
    );
    assert_eq!(RateLimiter::new(1, 1.0, 9).unwrap().evict_count(), 1);
    assert_eq!(RateLimiter::new(1, 1.0, 1).unwrap().evict_count(), 1);
}

#[test]
fn a_prune_at_of_one_keeps_only_the_newest_key() {
    let limiter = RateLimiter::new(2, 0.001, 1).unwrap();
    let now = Instant::now();
    limiter.check(Some(key(1)), now).unwrap();
    limiter.check(Some(key(2)), now).unwrap();
    let buckets = mutex::lock(&limiter.buckets);
    assert_eq!(buckets.len(), 1);
    assert!(buckets.contains_key(&Some(key(2))));
}

#[test]
fn a_zero_prune_at_returns_an_exception() {
    let err = RateLimiter::new(1, 1.0, 0).err().unwrap();
    assert_eq!(err.code(), "RATE_LIMIT_PRUNE_AT_INVALID");
    assert!(err.message().contains("prune_at must be above zero"));
}

async fn send(router: &Router, forwarded: &str) -> Response {
    let request = Request::builder()
        .uri("/")
        .header("cf-connecting-ip", forwarded)
        .body(Body::empty())
        .unwrap();
    router.clone().oneshot(request).await.unwrap()
}

#[tokio::test]
async fn answers_429_with_retry_after_and_a_json_body() {
    let router = Router::new()
        .route("/", get(|| async { StatusCode::NO_CONTENT }))
        .layer(from_fn_with_state(limiter(1, 0.1), rate_limit));
    assert_eq!(
        send(&router, "203.0.113.8").await.status(),
        StatusCode::NO_CONTENT
    );
    let refused = send(&router, "203.0.113.8").await;
    assert_eq!(refused.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(refused.headers().get(header::RETRY_AFTER).unwrap(), "10");
    let body = to_bytes(refused.into_body(), usize::MAX).await.unwrap();
    assert_eq!(body, r#"{"message":"too many requests"}"#);
    assert_eq!(
        send(&router, "203.0.113.9").await.status(),
        StatusCode::NO_CONTENT
    );
}
