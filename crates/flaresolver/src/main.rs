//! SPDX-License-Identifier: Unlicense

use flaresolver::{
    init_tracing, install_rustls_crypto_provider, run, ChromiumBrowserFactory, Config,
};
use flaresolver_protocol::FLARESOLVERR_VERSION;

#[tokio::main]
async fn main() {
    install_rustls_crypto_provider();
    let config = match Config::from_env() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    init_tracing(&config);
    tracing::info!("FlareSolverr {FLARESOLVERR_VERSION}");
    tracing::debug!("Debug log enabled");
    if config.captcha_solver_is_unused() {
        tracing::warn!("CAPTCHA_SOLVER is set but captcha solvers are unused");
    }
    let factory = ChromiumBrowserFactory::from_config(&config);
    if let Err(e) = run(config, factory).await {
        tracing::error!("{e}");
        std::process::exit(1);
    }
}
