#[test]
fn a_tls_url_is_accepted() {
    redis::Client::open("rediss://default:secret@redis.example.com:6379").unwrap();
}
