//! Session map matching `src/sessions.py`.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use flaresolver_protocol::Proxy;
use tokio::sync::Mutex;
use uuid::Uuid;

use crate::factory::BrowserFactory;

struct SessionEntry {
    created_at: Instant,
}

#[derive(Default)]
pub struct SessionsStorage {
    sessions: Mutex<HashMap<String, SessionEntry>>,
}

impl SessionsStorage {
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn create(
        &self,
        session_id: Option<String>,
        proxy: Option<&Proxy>,
        force_new: bool,
        factory: &dyn BrowserFactory,
    ) -> Result<(String, bool), String> {
        let id = match session_id.filter(|s| !s.is_empty()) {
            Some(id) => id,
            None => Uuid::new_v4().to_string(),
        };

        if force_new {
            let _ = self.destroy(&id, factory).await;
        }

        {
            let guard = self.sessions.lock().await;
            if guard.contains_key(&id) {
                return Ok((id, false));
            }
        }

        factory.launch(&id, proxy).await?;
        let mut guard = self.sessions.lock().await;
        if guard.contains_key(&id) {
            drop(guard);
            let _ = factory.quit(&id).await;
            return Ok((id, false));
        }
        guard.insert(
            id.clone(),
            SessionEntry {
                created_at: Instant::now(),
            },
        );
        Ok((id, true))
    }

    pub async fn destroy(&self, session_id: &str, factory: &dyn BrowserFactory) -> bool {
        let existed = self.sessions.lock().await.remove(session_id).is_some();
        if existed {
            let _ = factory.quit(session_id).await;
        }
        existed
    }

    pub async fn list(&self) -> Vec<String> {
        self.sessions.lock().await.keys().cloned().collect()
    }

    pub async fn get_or_create(
        &self,
        session_id: &str,
        ttl: Option<Duration>,
        factory: &dyn BrowserFactory,
        proxy: Option<&Proxy>,
    ) -> Result<(String, bool), String> {
        let expired = {
            let guard = self.sessions.lock().await;
            match (guard.get(session_id), ttl) {
                (Some(s), Some(ttl)) => s.created_at.elapsed() > ttl,
                _ => false,
            }
        };
        self.create(Some(session_id.to_string()), proxy, expired, factory)
            .await
    }
}
