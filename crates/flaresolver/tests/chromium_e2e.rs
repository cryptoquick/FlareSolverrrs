//! Optional Chromium e2e. Not in the default test set.
//! Run: `cargo test -p flaresolver --features browser-e2e -- --ignored`
//! Do not enable `browser-e2e` on the hermetic gate.
#![cfg(feature = "browser-e2e")]

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use flaresolver::{build_app, ChromiumBrowserFactory, Config};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

#[tokio::test]
#[ignore = "spawns Chromium; opt-in via --features browser-e2e -- --ignored"]
async fn request_get_with_chromium_factory() {
    let config = Config::default();
    let factory = ChromiumBrowserFactory::from_config(&config);
    let (app, _) = build_app(config, factory);
    let url = std::env::var("TEST_URL").unwrap_or_else(|_| "https://www.google.com".into());
    let response = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/v1")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    serde_json::to_vec(&json!({
                        "cmd": "request.get",
                        "url": url,
                        "maxTimeout": 30000
                    }))
                    .unwrap(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let body: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(body["status"], "ok");
    let ua = body["solution"]["userAgent"].as_str().unwrap_or("");
    assert!(ua.contains("Chrome/"), "userAgent={ua}");
}
