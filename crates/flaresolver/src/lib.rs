//! FlareSolverr 3.5.2 compatible HTTP API.
//! Default bind is 127.0.0.1, not upstream 0.0.0.0.
//! SPDX-License-Identifier: Unlicense

pub mod chromium_factory;
pub mod config;
pub mod dispatch;
pub mod factory;
pub mod metrics;
pub mod server;
pub mod sessions;
pub mod state;

pub use chromium_factory::ChromiumBrowserFactory;
pub use config::{init_tracing, Config};
pub use factory::{BrowserFactory, FakeBrowserFactory, SolveMethod, DEFAULT_USER_AGENT};
pub use metrics::{metrics_router, result_label, Metrics};
pub use server::{build_app, router, run};
pub use sessions::SessionsStorage;
pub use state::AppState;

pub fn install_rustls_crypto_provider() {
    let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
}
