use std::path::{Path, PathBuf};
use std::{env, fs, process};

use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode};
use tokio::sync::Mutex;
use tower::ServiceExt as _;

use ian_framework_rs::http::router::spa::*;

static WORKING_DIR: Mutex<()> = Mutex::const_new(());

fn make_root(name: &str, with_dist: bool) -> PathBuf {
    let root = env::temp_dir().join(format!("my-app-spa-{name}-{}", process::id()));
    let _ = fs::remove_dir_all(&root);
    fs::create_dir_all(&root).unwrap();
    if with_dist {
        let dist = root.join("frontend/dist");
        fs::create_dir_all(dist.join("assets")).unwrap();
        fs::write(dist.join("index.html"), "index").unwrap();
        fs::write(dist.join("assets/app.js"), "script").unwrap();
    }
    root
}

async fn get(root: &Path, uri: &str) -> (StatusCode, String, String) {
    let _guard = WORKING_DIR.lock().await;
    env::set_current_dir(root).unwrap();
    let response = spa_router()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    let status = response.status();
    let content_type = response
        .headers()
        .get("content-type")
        .map_or_default(|value| value.to_str().unwrap().to_owned());
    let body = to_bytes(response.into_body(), usize::MAX).await.unwrap();
    (
        status,
        content_type,
        String::from_utf8(body.to_vec()).unwrap(),
    )
}

async fn cache_control(root: &Path, uri: &str) -> String {
    let _guard = WORKING_DIR.lock().await;
    env::set_current_dir(root).unwrap();
    let response = spa_router()
        .oneshot(Request::builder().uri(uri).body(Body::empty()).unwrap())
        .await
        .unwrap();
    response
        .headers()
        .get("cache-control")
        .map_or_default(|value| value.to_str().unwrap().to_owned())
}

#[tokio::test]
async fn only_a_file_in_assets_is_cached() {
    let root = make_root("cache", true);
    fs::write(root.join("frontend/dist/favicon.ico"), "icon").unwrap();
    assert_eq!(
        cache_control(&root, "/assets/app.js").await,
        "public, max-age=31536000, immutable"
    );
    for uri in ["/", "/assets", "/some/route", "/favicon.ico"] {
        assert_eq!(cache_control(&root, uri).await, "no-cache");
    }
    assert_eq!(cache_control(&root, "/assets/old.js").await, "");
}

#[tokio::test]
async fn existing_file_is_served_with_its_type() {
    let root = make_root("file", true);
    let (status, content_type, body) = get(&root, "/assets/app.js").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "text/javascript; charset=utf-8");
    assert_eq!(body, "script");
}

#[tokio::test]
async fn root_serves_index() {
    let root = make_root("root", true);
    let (status, content_type, body) = get(&root, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(content_type, "text/html; charset=utf-8");
    assert_eq!(body, "index");
}

#[tokio::test]
async fn missing_file_serves_index() {
    let root = make_root("missing", true);
    let (status, _, body) = get(&root, "/some/route").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "index");
}

#[tokio::test]
async fn missing_file_name_is_not_found() {
    let root = make_root("missing-file", true);
    for uri in ["/assets/old.js", "/favicon.ico"] {
        let (status, content_type, body) = get(&root, uri).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert_eq!(content_type, "application/json");
        assert!(!body.contains("index"));
    }
}

#[tokio::test]
async fn path_outside_dist_is_not_served() {
    let root = make_root("outside", true);
    fs::write(root.join("secret.txt"), "secret").unwrap();
    fs::write(root.join("secret"), "secret").unwrap();
    let (status, _, body) = get(&root, "/../../secret.txt").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert!(!body.contains("secret"));
    let (status, _, body) = get(&root, "/../../secret").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, "index");
}

#[tokio::test]
async fn missing_dist_directory_is_internal_error() {
    let root = make_root("no-dist", false);
    let (status, _, body) = get(&root, "/").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert!(!body.contains("no-dist"));
}

#[tokio::test]
async fn unreadable_index_is_internal_error() {
    let root = make_root("no-index", true);
    fs::remove_file(root.join("frontend/dist/index.html")).unwrap();
    let (status, _, _) = get(&root, "/some/route").await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
}

#[test]
fn unknown_extension_is_octet_stream() {
    assert_eq!(static_type(Path::new("a.bin")), "application/octet-stream");
    assert_eq!(static_type(Path::new("a")), "application/octet-stream");
}
