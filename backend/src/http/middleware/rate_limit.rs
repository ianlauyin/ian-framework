use std::collections::HashMap;
use std::net::IpAddr;
use std::net::Ipv6Addr;
use std::sync::Arc;
use std::sync::Mutex;
use std::sync::PoisonError;
use std::time::Duration;
use std::time::Instant;

use axum::extract::Request;
use axum::extract::State;
use axum::http::HeaderValue;
use axum::http::header;
use axum::middleware::Next;
use axum::response::IntoResponse as _;
use axum::response::Response;

use crate::app_error;
use crate::app_error::AppError;
use crate::http::error_response;
use crate::http::headers::cloudflare_client_ip;
use crate::logging::LogEvent;
use crate::logging::record_event;

pub const RATE_LIMIT_PRUNE_AT_INVALID: &str = "RATE_LIMIT_PRUNE_AT_INVALID";

pub const UNKNOWN_WAIT: Duration = Duration::from_secs(3600);

#[derive(Clone)]
pub struct RateLimiter {
    capacity: f64,
    refill_per_sec: f64,
    prune_at: usize,
    pub buckets: Arc<Mutex<HashMap<Option<IpAddr>, TokenBucket>>>,
}

impl RateLimiter {
    pub fn new(capacity: u32, refill_per_sec: f64, prune_at: usize) -> Result<Self, AppError> {
        if prune_at == 0 {
            return Err(app_error!(
                code = RATE_LIMIT_PRUNE_AT_INVALID,
                "rate limiter prune_at must be above zero",
            ));
        }
        Ok(Self {
            capacity: f64::from(capacity),
            refill_per_sec: refill_per_sec.max(0.0),
            prune_at,
            buckets: Arc::new(Mutex::new(HashMap::new())),
        })
    }

    pub fn check(&self, key: Option<IpAddr>, now: Instant) -> Result<(), AppError> {
        let mut buckets = self.buckets.lock().unwrap_or_else(PoisonError::into_inner);
        self.make_room(&mut buckets, key, now);
        let bucket = buckets.entry(key).or_insert(TokenBucket {
            tokens: self.capacity,
            updated: now,
        });
        bucket.tokens = self.refilled(bucket, now);
        bucket.updated = now;
        if bucket.tokens < 1.0 {
            return Err(app_error!(
                code = error_response::TOO_MANY_REQUESTS,
                "too many requests",
            ));
        }
        bucket.tokens -= 1.0;
        Ok(())
    }

    pub fn retry_after(&self, key: Option<IpAddr>, now: Instant) -> Duration {
        if self.refill_per_sec <= 0.0 {
            return UNKNOWN_WAIT;
        }
        let buckets = self.buckets.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(bucket) = buckets.get(&key) else {
            return UNKNOWN_WAIT;
        };
        let tokens = self.refilled(bucket, now);
        if tokens >= 1.0 {
            return Duration::ZERO;
        }
        Duration::try_from_secs_f64((1.0 - tokens) / self.refill_per_sec).unwrap_or(UNKNOWN_WAIT)
    }

    fn make_room(
        &self,
        buckets: &mut HashMap<Option<IpAddr>, TokenBucket>,
        key: Option<IpAddr>,
        now: Instant,
    ) {
        if buckets.len() < self.prune_at || buckets.contains_key(&key) {
            return;
        }
        buckets.retain(|_, bucket| self.refilled(bucket, now) < self.capacity);
        if buckets.len() < self.prune_at {
            return;
        }
        let mut used: Vec<(Instant, Option<IpAddr>)> = buckets
            .iter()
            .map(|(key, bucket)| (bucket.updated, *key))
            .collect();
        let count = self.evict_count().min(used.len());
        used.select_nth_unstable_by_key(count - 1, |(updated, _)| *updated);
        for (_, key) in used.into_iter().take(count) {
            buckets.remove(&key);
        }
        record_event(
            LogEvent::warn("HTTP/rateLimitEvicted")
                .with_context("prune_at", self.prune_at as u64)
                .with_context("evicted", count as u64),
        );
    }

    pub fn evict_count(&self) -> usize {
        (self.prune_at / 10).max(1)
    }

    fn refilled(&self, bucket: &TokenBucket, now: Instant) -> f64 {
        let elapsed = now.saturating_duration_since(bucket.updated).as_secs_f64();
        (bucket.tokens + elapsed * self.refill_per_sec).min(self.capacity)
    }
}

pub async fn rate_limit(
    State(limiter): State<RateLimiter>,
    request: Request,
    next: Next,
) -> Response {
    let key = rate_limit_ip_key(cloudflare_client_ip(request.headers()).unwrap_or_default());
    let now = Instant::now();
    match limiter.check(key, now) {
        Ok(()) => next.run(request).await,
        Err(error) => {
            let seconds = limiter.retry_after(key, now).as_secs_f64().ceil().max(1.0) as u64;
            let mut response = error.into_response();
            response
                .headers_mut()
                .insert(header::RETRY_AFTER, HeaderValue::from(seconds));
            response
        }
    }
}

pub struct TokenBucket {
    tokens: f64,
    updated: Instant,
}

pub fn rate_limit_ip_key(ip: &str) -> Option<IpAddr> {
    match ip.parse::<IpAddr>().ok()? {
        IpAddr::V6(v6) => {
            let mut octets = v6.octets();
            // ian-project-lint-ignore no-panic-prone-operations: `octets` has 16 bytes
            octets[8..].fill(0);
            Some(IpAddr::V6(Ipv6Addr::from(octets)))
        }
        v4 @ IpAddr::V4(_) => Some(v4),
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
    use axum::routing::get;
    use std::net::Ipv4Addr;
    use tower::ServiceExt as _;

    const PRUNE_AT: usize = 100;

    fn limiter(capacity: u32, refill_per_sec: f64) -> RateLimiter {
        RateLimiter::new(capacity, refill_per_sec, PRUNE_AT).unwrap()
    }

    fn key(index: usize) -> IpAddr {
        IpAddr::V4(Ipv4Addr::from(index as u32))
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
        assert_eq!(limiter.buckets.lock().unwrap().len(), 1);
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
        let buckets = limiter.buckets.lock().unwrap();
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
        let buckets = limiter.buckets.lock().unwrap();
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

    #[test]
    fn an_ipv6_network_shares_one_key() {
        assert_eq!(
            rate_limit_ip_key("2001:db8:1:2:aaaa::1"),
            rate_limit_ip_key("2001:db8:1:2:bbbb::2")
        );
        assert_ne!(
            rate_limit_ip_key("2001:db8:1:2::1"),
            rate_limit_ip_key("2001:db8:1:3::1")
        );
        assert_eq!(rate_limit_ip_key("192.0.2.1"), "192.0.2.1".parse().ok());
        assert_eq!(rate_limit_ip_key(""), None);
    }
}
