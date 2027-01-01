//! Axum routes matching `src/flaresolverr.py`.

use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::Bytes;
use axum::extract::State;
use axum::http::{StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use flaresolver_protocol::{
    merge_env_proxy, HealthResponse, HttpErrorBody, IndexResponse, V1Request, V1Response,
    FLARESOLVERR_VERSION, MSG_READY, STATUS_OK,
};
use serde_json::Value;

use crate::config::Config;
use crate::dispatch;
use crate::factory::BrowserFactory;
use crate::metrics::{metrics_router, Metrics};
use crate::sessions::SessionsStorage;
use crate::state::AppState;

pub fn build_app(config: Config, factory: impl BrowserFactory + 'static) -> (Router, Arc<Metrics>) {
    let metrics = Arc::new(Metrics::new());
    let app = router(AppState {
        config: Arc::new(config),
        factory: Arc::new(factory),
        sessions: Arc::new(SessionsStorage::new()),
        metrics: metrics.clone(),
    });
    (app, metrics)
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/v1", post(v1))
        .fallback(not_found)
        .with_state(state)
}

pub async fn run(
    config: Config,
    factory: impl BrowserFactory + 'static,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    crate::install_rustls_crypto_provider();
    let addr = config.listen_addr()?;
    let prom_addr = if config.prometheus_enabled {
        Some(config.prometheus_addr()?)
    } else {
        None
    };

    let metrics = Arc::new(Metrics::new());
    if let Some(prom_addr) = prom_addr {
        let m = metrics.clone();
        tokio::spawn(async move {
            match tokio::net::TcpListener::bind(prom_addr).await {
                Ok(listener) => {
                    tracing::info!("Serving Prometheus exporter on http://{prom_addr}/metrics");
                    if let Err(e) = axum::serve(listener, metrics_router(m)).await {
                        tracing::error!("prometheus exporter failed: {e}");
                    }
                }
                Err(e) => tracing::error!("prometheus bind {prom_addr} failed: {e}"),
            }
        });
    }

    let app = router(AppState {
        config: Arc::new(config),
        factory: Arc::new(factory),
        sessions: Arc::new(SessionsStorage::new()),
        metrics,
    });
    tracing::info!("Listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn index(State(state): State<AppState>) -> Json<IndexResponse> {
    tracing::info!("Incoming request => GET /");
    Json(IndexResponse {
        msg: MSG_READY.to_string(),
        version: FLARESOLVERR_VERSION.to_string(),
        user_agent: state.factory.user_agent(),
    })
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: STATUS_OK.to_string(),
    })
}

async fn not_found(uri: Uri) -> (StatusCode, Json<HttpErrorBody>) {
    (
        StatusCode::NOT_FOUND,
        Json(HttpErrorBody::not_found(uri.path())),
    )
}

async fn v1(State(state): State<AppState>, bytes: Bytes) -> Response {
    let start = now_ms();
    let mut value: Value = if bytes.is_empty() {
        serde_json::json!({})
    } else {
        match serde_json::from_slice(&bytes) {
            Ok(v) => v,
            Err(e) => {
                return stamped_error(start, format!("Error: {e}"));
            }
        }
    };

    merge_env_proxy(
        &mut value,
        state.config.proxy_url.as_deref(),
        state.config.proxy_username.as_deref(),
        state.config.proxy_password.as_deref(),
    );

    let req: V1Request = match serde_json::from_value(value) {
        Ok(r) => r,
        Err(e) => return stamped_error(start, format!("Error: {e}")),
    };

    tracing::info!(
        "Incoming request => POST /v1 body: {}",
        serde_json::to_string(&req).unwrap_or_default()
    );

    let req_url = req.url.clone();
    let mut res = dispatch::handle(&state, req).await;
    stamp(&mut res, start);
    tracing::info!(
        "Response in {} s",
        ((res.end_timestamp.unwrap_or(start) - start) as f64) / 1000.0
    );
    state.metrics.observe_v1(req_url.as_deref(), &res);
    let code = if res.error_500 {
        StatusCode::INTERNAL_SERVER_ERROR
    } else {
        StatusCode::OK
    };
    (code, Json(res)).into_response()
}

fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

fn stamp(res: &mut V1Response, start: i64) {
    res.start_timestamp = Some(start);
    res.end_timestamp = Some(now_ms());
    res.version = Some(FLARESOLVERR_VERSION.to_string());
}

fn stamped_error(start: i64, message: String) -> Response {
    let mut res = V1Response {
        error_500: true,
        status: Some(flaresolver_protocol::STATUS_ERROR.to_string()),
        message: Some(message),
        ..V1Response::default()
    };
    stamp(&mut res, start);
    (StatusCode::INTERNAL_SERVER_ERROR, Json(res)).into_response()
}
