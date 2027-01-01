//! HTTP contract from `src/tests.py` and `src/flaresolverr.py`,
//! including session commands and Prometheus names.

mod common;

use axum::http::StatusCode;
use common::{app, app_with, empty_config, get_json, post_v1};
use flaresolver::{result_label, FakeBrowserFactory, Metrics};
use serde_json::json;
use std::time::{Duration, Instant};

#[tokio::test]
async fn get_root_ready_message() {
    let app = app();
    let (status, body) = get_json(&app, "/").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["msg"], "FlareSolverr is ready!");
    assert_eq!(body["version"], "3.5.2");
    assert!(body["userAgent"].as_str().unwrap().contains("Chrome/"));
}

#[tokio::test]
async fn get_health_status_ok() {
    let app = app();
    let (status, body) = get_json(&app, "/health").await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({"status": "ok"}));
}

#[tokio::test]
async fn not_found_json_shape() {
    let app = app();
    let (status, body) = get_json(&app, "/wrong").await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "Not found: '/wrong'");
    assert_eq!(body["status_code"], 404);
}

#[tokio::test]
async fn v1_wrong_cmd_is_500_with_timestamps_and_version() {
    let app = app();
    let (status, body) = post_v1(&app, json!({"cmd": "request.bad"})).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["status"], "error");
    assert_eq!(
        body["message"],
        "Error: Request parameter 'cmd' = 'request.bad' is invalid."
    );
    assert_eq!(body["version"], "3.5.2");
    let start = body["startTimestamp"].as_i64().unwrap();
    let end = body["endTimestamp"].as_i64().unwrap();
    assert!(start > 10_000);
    assert!(end >= start);
}

#[tokio::test]
async fn v1_missing_cmd() {
    let app = app();
    let (status, body) = post_v1(&app, json!({})).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body["message"],
        "Error: Request parameter 'cmd' is mandatory."
    );
}

#[tokio::test]
async fn v1_get_missing_url() {
    let app = app();
    let (status, body) = post_v1(&app, json!({"cmd": "request.get"})).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body["message"],
        "Error: Request parameter 'url' is mandatory in 'request.get' command."
    );
}

#[tokio::test]
async fn v1_get_with_post_data_python_message() {
    let app = app();
    let (status, body) = post_v1(
        &app,
        json!({
            "cmd": "request.get",
            "url": "https://www.google.com",
            "postData": "a=b"
        }),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body["message"],
        "Error: Cannot use 'postBody' when sending a GET request."
    );
}

#[tokio::test]
async fn v1_post_missing_post_data() {
    let app = app();
    let (status, body) = post_v1(&app, json!({"cmd": "request.post"})).await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body["message"],
        "Error: Request parameter 'postData' is mandatory in 'request.post' command."
    );
}

#[tokio::test]
async fn scheme_allowlist_rejects_file_and_chrome() {
    let app = app();
    for url in ["file:///etc/passwd", "chrome://settings"] {
        let (status, body) = post_v1(
            &app,
            json!({"cmd": "request.get", "url": url, "maxTimeout": 1000}),
        )
        .await;
        assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
        assert_eq!(
            body["message"],
            "Error: Request parameter 'url' must use http or https."
        );
    }
}

#[tokio::test]
async fn max_timeout_default_is_60000_on_handler() {
    let factory = FakeBrowserFactory::default();
    let seen = factory.clone();
    let (app, _) = app_with(empty_config(), factory);
    let (status, body) = post_v1(
        &app,
        json!({"cmd": "request.get", "url": "https://www.google.com"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let last = seen.last_request().expect("solve ran");
    assert_eq!(last.max_timeout, Some(60000));
    assert_eq!(body["status"], "ok");
}

#[tokio::test]
async fn max_timeout_10ms_times_out_with_python_message() {
    let factory = FakeBrowserFactory::with_delay(Duration::from_millis(80));
    let (app, _) = app_with(empty_config(), factory);
    let (status, body) = post_v1(
        &app,
        json!({
            "cmd": "request.get",
            "url": "https://www.google.com",
            "maxTimeout": 10
        }),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(
        body["message"],
        "Error: Error solving the challenge. Timeout after 0.01 seconds."
    );
}

#[tokio::test]
async fn request_get_ok_camel_case_solution() {
    let app = app();
    let (status, body) = post_v1(
        &app,
        json!({
            "cmd": "request.get",
            "url": "https://www.google.com",
            "maxTimeout": 1000
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["message"], "Challenge not detected!");
    assert_eq!(body["version"], "3.5.2");
    assert!(body.get("startTimestamp").is_some());
    assert!(body.get("endTimestamp").is_some());
    assert_eq!(body["solution"]["status"], 200);
    assert!(body["solution"]["userAgent"]
        .as_str()
        .unwrap()
        .contains("Chrome/"));
}

#[tokio::test]
async fn return_only_cookies_omits_headers_and_response() {
    let app = app();
    let (status, body) = post_v1(
        &app,
        json!({
            "cmd": "request.get",
            "url": "https://www.google.com",
            "returnOnlyCookies": true,
            "maxTimeout": 1000
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["solution"].get("headers").is_none() || body["solution"]["headers"].is_null());
    assert!(body["solution"].get("response").is_none() || body["solution"]["response"].is_null());
    assert!(body["solution"].get("cookies").is_some());
}

#[tokio::test]
async fn proxy_env_merge_when_body_has_no_proxy() {
    let mut config = empty_config();
    config.proxy_url = Some("http://127.0.0.1:8080".into());
    config.proxy_username = Some("testuser".into());
    config.proxy_password = Some("testpass".into());
    let factory = FakeBrowserFactory::default();
    let seen = factory.clone();
    let (app, _) = app_with(config, factory);
    let (status, _) = post_v1(
        &app,
        json!({
            "cmd": "request.get",
            "url": "https://www.google.com",
            "maxTimeout": 1000
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let last = seen.last_request().unwrap();
    let proxy = last.proxy.expect("merged proxy");
    assert_eq!(proxy.url, "http://127.0.0.1:8080");
    assert_eq!(proxy.username.as_deref(), Some("testuser"));
    assert_eq!(proxy.password.as_deref(), Some("testpass"));
}

#[tokio::test]
async fn body_proxy_wins_over_env() {
    let mut config = empty_config();
    config.proxy_url = Some("http://env:1".into());
    let factory = FakeBrowserFactory::default();
    let seen = factory.clone();
    let (app, _) = app_with(config, factory);
    let (status, _) = post_v1(
        &app,
        json!({
            "cmd": "request.get",
            "url": "https://www.google.com",
            "maxTimeout": 1000,
            "proxy": {"url": "http://body:1"}
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        seen.last_request().unwrap().proxy.unwrap().url,
        "http://body:1"
    );
}

#[tokio::test]
async fn concurrent_requests_are_not_serialized() {
    let factory = FakeBrowserFactory::with_delay(Duration::from_millis(200));
    let (app, _) = app_with(empty_config(), factory);
    let start = Instant::now();
    let a = post_v1(
        &app,
        json!({"cmd": "request.get", "url": "https://www.google.com", "maxTimeout": 5000}),
    );
    let b = post_v1(
        &app,
        json!({"cmd": "request.get", "url": "https://www.google.com", "maxTimeout": 5000}),
    );
    let ((sa, ba), (sb, bb)) = tokio::join!(a, b);
    let elapsed = start.elapsed();
    assert_eq!(sa, StatusCode::OK);
    assert_eq!(sb, StatusCode::OK);
    assert_eq!(ba["status"], "ok");
    assert_eq!(bb["status"], "ok");
    assert!(
        elapsed < Duration::from_millis(350),
        "requests were serialized: {elapsed:?}"
    );
}

#[tokio::test]
async fn sessions_create_list_destroy_python_messages() {
    let app = app();

    let (status, body) = post_v1(&app, json!({"cmd": "sessions.create"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["message"], "Session created successfully.");
    let sid = body["session"].as_str().unwrap().to_string();
    assert!(!sid.is_empty());

    let (status, body) = post_v1(
        &app,
        json!({"cmd": "sessions.create", "session": "test_sessions"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["message"], "Session created successfully.");
    assert_eq!(body["session"], "test_sessions");

    let (status, body) = post_v1(
        &app,
        json!({"cmd": "sessions.create", "session": "test_sessions"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["message"], "Session already exists.");
    assert_eq!(body["session"], "test_sessions");

    let (status, body) = post_v1(&app, json!({"cmd": "sessions.list"})).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["message"], "");
    let sessions = body["sessions"].as_array().unwrap();
    let ids: Vec<&str> = sessions.iter().filter_map(|v| v.as_str()).collect();
    assert!(ids.contains(&sid.as_str()));
    assert!(ids.contains(&"test_sessions"));

    let (status, body) = post_v1(
        &app,
        json!({"cmd": "sessions.destroy", "session": "test_sessions"}),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["status"], "ok");
    assert_eq!(body["message"], "The session has been removed.");

    let (status, body) = post_v1(&app, json!({"cmd": "sessions.list"})).await;
    assert_eq!(status, StatusCode::OK);
    let sessions = body["sessions"].as_array().unwrap();
    let ids: Vec<&str> = sessions.iter().filter_map(|v| v.as_str()).collect();
    assert!(!ids.contains(&"test_sessions"));

    let (status, body) = post_v1(
        &app,
        json!({"cmd": "sessions.destroy", "session": "test_sessions"}),
    )
    .await;
    assert_eq!(status, StatusCode::INTERNAL_SERVER_ERROR);
    assert_eq!(body["status"], "error");
    assert_eq!(body["message"], "Error: The session doesn't exist.");
}

#[test]
fn result_labels_match_python_plugin() {
    assert_eq!(result_label("Challenge solved!"), "solved");
    assert_eq!(result_label("Challenge not detected!"), "not_detected");
    assert_eq!(
        result_label("Error: Error solving the challenge. Timeout after 0.01 seconds."),
        "error"
    );
    assert_eq!(result_label(""), "unknown");
    assert_eq!(result_label("Session created successfully."), "unknown");
}

#[test]
fn metric_names_and_label_sets() {
    let metrics = Metrics::new();
    metrics.observe("nowsecure.nl", "not_detected", 5.858);
    metrics.observe("nowsecure.nl", "solved", 1.0);
    metrics.observe("unknown", "error", 0.5);
    metrics.observe("example.com", "unknown", 0.1);
    let text = metrics.encode();
    assert!(
        text.contains("flaresolverr_request"),
        "missing flaresolverr_request: {text}"
    );
    assert!(
        text.contains("flaresolverr_request_duration"),
        "missing flaresolverr_request_duration: {text}"
    );
    assert!(text.contains("domain=\"nowsecure.nl\""));
    assert!(text.contains("result=\"solved\""));
    assert!(text.contains("result=\"not_detected\""));
    assert!(text.contains("result=\"error\""));
    assert!(text.contains("result=\"unknown\""));
    assert!(text.contains("le=\"0\"") || text.contains("le=\"0.0\""));
    assert!(text.contains("le=\"10\"") || text.contains("le=\"10.0\""));
    assert!(text.contains("le=\"25\"") || text.contains("le=\"25.0\""));
    assert!(text.contains("le=\"50\"") || text.contains("le=\"50.0\""));
}

#[tokio::test]
async fn v1_request_increments_flaresolverr_request() {
    let factory = FakeBrowserFactory::default();
    let (app, metrics) = app_with(empty_config(), factory);
    let (status, _) = post_v1(
        &app,
        json!({
            "cmd": "request.get",
            "url": "https://nowsecure.nl",
            "maxTimeout": 1000
        }),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let text = metrics.encode();
    assert!(text.contains("flaresolverr_request"));
    assert!(text.contains("flaresolverr_request_duration"));
    assert!(text.contains("domain=\"nowsecure.nl\""));
    assert!(text.contains("result=\"not_detected\""));
}

#[tokio::test]
async fn metrics_http_exposes_prometheus_names() {
    use axum::body::Body;
    use axum::http::Request;
    use http_body_util::BodyExt;
    use std::sync::Arc;
    use tower::ServiceExt;

    let metrics = Arc::new(Metrics::new());
    metrics.observe("nowsecure.nl", "solved", 1.0);
    let app = flaresolver::metrics_router(metrics);
    let response = app
        .oneshot(
            Request::builder()
                .uri("/metrics")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(response.status(), StatusCode::OK);
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("flaresolverr_request"));
    assert!(text.contains("flaresolverr_request_duration"));
    assert!(text.contains("result=\"solved\""));
}

#[tokio::test]
async fn health_and_index_do_not_export_request_metrics() {
    let factory = FakeBrowserFactory::default();
    let (app, metrics) = app_with(empty_config(), factory);
    let _ = get_json(&app, "/").await;
    let _ = get_json(&app, "/health").await;
    let text = metrics.encode();
    assert!(
        !text.contains("flaresolverr_request{") && !text.contains("flaresolverr_request_total"),
        "index/health should skip counters: {text}"
    );
}
