//! Shared HTTP helpers for contract tests.

use axum::body::Body;
use axum::http::{header, Request, StatusCode};
use axum::Router;
use flaresolver::{build_app, Config, FakeBrowserFactory, Metrics};
use http_body_util::BodyExt;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tower::ServiceExt;

pub fn empty_config() -> Config {
    Config::from_map(&HashMap::new()).expect("default config")
}

pub fn app() -> Router {
    build_app(empty_config(), FakeBrowserFactory::default()).0
}

pub fn app_with(config: Config, factory: FakeBrowserFactory) -> (Router, Arc<Metrics>) {
    build_app(config, factory)
}

pub async fn get_json(app: &Router, path: &str) -> (StatusCode, Value) {
    call(
        app,
        Request::builder().uri(path).body(Body::empty()).unwrap(),
    )
    .await
}

pub async fn post_v1(app: &Router, body: Value) -> (StatusCode, Value) {
    call(
        app,
        Request::builder()
            .method("POST")
            .uri("/v1")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(serde_json::to_vec(&body).unwrap()))
            .unwrap(),
    )
    .await
}

pub async fn call(app: &Router, req: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(req).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json)
}
