use std::io;
use std::path::Path;
use std::path::PathBuf;

use axum::Router;
use axum::body::Body;
use axum::http::Request;
use axum::http::StatusCode;
use axum::http::header;
use axum::response::IntoResponse as _;
use axum::response::Response;
use tokio::fs;

use crate::app_error;
use crate::app_error::ErrorSeverity;
use crate::http::error_response::INTERNAL_ERROR;
use crate::http::error_response::NOT_FOUND;
use crate::logging::LogEvent;
use crate::logging::record_event;

const FRONTEND_DIST_DIR: &str = "frontend/dist";
const HASHED_DIR: &str = "assets";
const CACHE_HASHED: &str = "public, max-age=31536000, immutable";
const CACHE_CHECKED: &str = "no-cache";

pub fn spa_router() -> Router {
    Router::new().fallback(serve_spa_request)
}

pub fn static_file_content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|ext| ext.to_str()).unwrap_or("") {
        "html" => "text/html; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "js" => "text/javascript; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "woff2" => "font/woff2",
        "json" => "application/json",
        "webmanifest" => "application/manifest+json",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

async fn serve_spa_request(request: Request<Body>) -> Response {
    let dist = Path::new(FRONTEND_DIST_DIR);
    let root = match fs::canonicalize(dist).await {
        Ok(root) => root,
        Err(error) => {
            return internal_error("SPA/distMissing", dist, "spa is missing", error);
        }
    };
    let relative = request.uri().path().trim_start_matches('/');
    let target = match find_static_file(&root, relative).await {
        Some(path) => path,
        None if is_file_name(relative) => {
            return app_error!(
                severity = ErrorSeverity::Warn,
                code = NOT_FOUND,
                "file not found"
            )
            .into_response();
        }
        None => root.join("index.html"),
    };
    let bytes = match fs::read(&target).await {
        Ok(bytes) => bytes,
        Err(error) => {
            return internal_error("SPA/fileUnreadable", &target, "spa is missing", error);
        }
    };
    let hashed = target
        .strip_prefix(&root)
        .is_ok_and(|path| path.starts_with(HASHED_DIR));
    let cache = if hashed { CACHE_HASHED } else { CACHE_CHECKED };
    Response::builder()
        .header(header::CONTENT_TYPE, static_file_content_type(&target))
        .header(header::CACHE_CONTROL, cache)
        .body(Body::from(bytes))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

async fn find_static_file(root: &Path, relative: &str) -> Option<PathBuf> {
    if relative.is_empty() {
        return None;
    }
    let path = fs::canonicalize(root.join(relative)).await.ok()?;
    if !path.starts_with(root) || !fs::metadata(&path).await.ok()?.is_file() {
        return None;
    }
    Some(path)
}

fn is_file_name(relative: &str) -> bool {
    relative
        .rsplit('/')
        .next()
        .is_some_and(|name| name.contains('.') && !name.starts_with('.'))
}

fn internal_error(action: &str, path: &Path, message: &'static str, error: io::Error) -> Response {
    let logged = app_error!(code = INTERNAL_ERROR, message, source = error);
    record_event(
        LogEvent::error_from_error(action, &logged)
            .with_context("path", path.display().to_string()),
    );
    app_error!(code = INTERNAL_ERROR, message).into_response()
}

#[cfg(test)]
mod test {
    use super::*;
    use axum::body::to_bytes;
    use std::env;
    use std::fs;
    use std::process;
    use tokio::sync::Mutex;
    use tower::ServiceExt as _;

    #[test]
    fn unknown_extension_is_octet_stream() {
        assert_eq!(
            static_file_content_type(Path::new("a.bin")),
            "application/octet-stream"
        );
        assert_eq!(
            static_file_content_type(Path::new("a")),
            "application/octet-stream"
        );
    }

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
}
