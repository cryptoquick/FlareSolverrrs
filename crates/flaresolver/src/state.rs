use std::sync::Arc;

use crate::config::Config;
use crate::factory::BrowserFactory;
use crate::metrics::Metrics;
use crate::sessions::SessionsStorage;

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub factory: Arc<dyn BrowserFactory>,
    pub sessions: Arc<SessionsStorage>,
    pub metrics: Arc<Metrics>,
}
