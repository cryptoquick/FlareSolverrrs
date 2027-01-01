//! Names from `src/metrics.py`; labels from `src/bottle_plugins/prometheus_plugin.py`.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{header, StatusCode};
use axum::response::IntoResponse;
use axum::routing::get;
use axum::Router;
use flaresolver_protocol::{
    hostname_from_url, V1Response, MSG_CHALLENGE_NOT_DETECTED, MSG_CHALLENGE_SOLVED,
};
use prometheus::{
    Encoder, HistogramOpts, HistogramVec, IntCounterVec, Opts, Registry, TextEncoder,
};

pub fn result_label(message: &str) -> &'static str {
    if message == MSG_CHALLENGE_SOLVED {
        "solved"
    } else if message == MSG_CHALLENGE_NOT_DETECTED {
        "not_detected"
    } else if message.starts_with("Error") {
        "error"
    } else {
        "unknown"
    }
}

pub struct Metrics {
    registry: Registry,
    request: IntCounterVec,
    duration: HistogramVec,
}

impl Metrics {
    pub fn new() -> Self {
        let registry = Registry::new();
        let request = IntCounterVec::new(
            Opts::new("flaresolverr_request", "Total requests with result"),
            &["domain", "result"],
        )
        .expect("flaresolverr_request");
        let duration = HistogramVec::new(
            HistogramOpts::new(
                "flaresolverr_request_duration",
                "Request duration in seconds",
            )
            .buckets(vec![0.0, 10.0, 25.0, 50.0]),
            &["domain"],
        )
        .expect("flaresolverr_request_duration");
        registry
            .register(Box::new(request.clone()))
            .expect("register flaresolverr_request");
        registry
            .register(Box::new(duration.clone()))
            .expect("register flaresolverr_request_duration");
        Self {
            registry,
            request,
            duration,
        }
    }

    pub fn observe(&self, domain: &str, result: &str, duration_secs: f64) {
        self.duration
            .with_label_values(&[domain])
            .observe(duration_secs);
        self.request.with_label_values(&[domain, result]).inc();
    }

    pub fn observe_v1(&self, req_url: Option<&str>, res: &V1Response) {
        let (Some(start), Some(end)) = (res.start_timestamp, res.end_timestamp) else {
            return;
        };
        let domain = res
            .solution
            .as_ref()
            .and_then(|s| s.url.as_deref())
            .and_then(hostname_from_url)
            .or_else(|| req_url.and_then(hostname_from_url))
            .unwrap_or_else(|| "unknown".to_string());
        let result = result_label(res.message.as_deref().unwrap_or(""));
        let secs = (end - start) as f64 / 1000.0;
        self.observe(&domain, result, secs);
    }

    pub fn encode(&self) -> String {
        let encoder = TextEncoder::new();
        let families = self.registry.gather();
        let mut buf = Vec::new();
        encoder
            .encode(&families, &mut buf)
            .expect("prometheus encode");
        String::from_utf8_lossy(&buf).into_owned()
    }
}

impl Default for Metrics {
    fn default() -> Self {
        Self::new()
    }
}

pub fn metrics_router(metrics: Arc<Metrics>) -> Router {
    Router::new()
        .route("/metrics", get(metrics_handler))
        .with_state(metrics)
}

async fn metrics_handler(State(metrics): State<Arc<Metrics>>) -> impl IntoResponse {
    let body = metrics.encode();
    (
        StatusCode::OK,
        [(
            header::CONTENT_TYPE,
            "text/plain; version=0.0.4; charset=utf-8",
        )],
        body,
    )
}
