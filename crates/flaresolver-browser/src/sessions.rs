//! Session TTL recreate and destroy. Matches `src/sessions.py`.

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use crate::chrome::DROP_SEQUENCE;
use crate::error::Result;

/// Session drop/destroy: Browser.close, SIGTERM, SIGKILL, remove-profile.
pub trait BrowserHandle: Send {
    fn shutdown(&mut self) -> impl Future<Output = ()> + Send + '_ {
        async {
            self.shutdown_sequence();
        }
    }

    fn shutdown_sequence(&mut self) {}
}

impl BrowserHandle for u8 {}

/// Records DROP_SEQUENCE for unit tests (no Chromium).
pub struct RecordingBrowser {
    pub steps: Arc<Mutex<Vec<String>>>,
    pub async_shutdowns: Arc<AtomicUsize>,
    done: bool,
}

impl RecordingBrowser {
    pub fn new() -> Self {
        Self {
            steps: Arc::new(Mutex::new(Vec::new())),
            async_shutdowns: Arc::new(AtomicUsize::new(0)),
            done: false,
        }
    }
}

impl Default for RecordingBrowser {
    fn default() -> Self {
        Self::new()
    }
}

impl BrowserHandle for RecordingBrowser {
    fn shutdown(&mut self) -> impl Future<Output = ()> + Send + '_ {
        self.async_shutdowns.fetch_add(1, Ordering::SeqCst);
        self.shutdown_sequence();
        async {}
    }

    fn shutdown_sequence(&mut self) {
        if self.done {
            return;
        }
        self.done = true;
        self.steps
            .lock()
            .unwrap()
            .extend(DROP_SEQUENCE.iter().map(|s| (*s).to_string()));
    }
}

impl Drop for RecordingBrowser {
    fn drop(&mut self) {
        self.shutdown_sequence();
    }
}

#[derive(Debug)]
pub struct Session<B> {
    pub session_id: String,
    pub browser: B,
    pub created_at: Instant,
}

impl<B> Session<B> {
    pub fn lifetime(&self) -> Duration {
        self.created_at.elapsed()
    }
}

#[derive(Debug, Default)]
pub struct SessionTable<B> {
    sessions: HashMap<String, Session<B>>,
}

impl<B: BrowserHandle> SessionTable<B> {
    pub fn new() -> Self {
        Self {
            sessions: HashMap::new(),
        }
    }

    pub async fn create_with<F>(
        &mut self,
        session_id: Option<String>,
        force_new: bool,
        factory: F,
    ) -> Result<(String, bool)>
    where
        F: FnOnce() -> Result<B>,
    {
        let id = session_id.unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
        if force_new {
            self.destroy(&id).await;
        }
        if self.sessions.contains_key(&id) {
            return Ok((id, false));
        }
        let browser = factory()?;
        self.sessions.insert(
            id.clone(),
            Session {
                session_id: id.clone(),
                browser,
                created_at: Instant::now(),
            },
        );
        Ok((id, true))
    }

    pub fn get(&self, session_id: &str) -> Option<&Session<B>> {
        self.sessions.get(session_id)
    }

    pub fn get_mut(&mut self, session_id: &str) -> Option<&mut Session<B>> {
        self.sessions.get_mut(session_id)
    }

    pub async fn get_or_recreate<F>(
        &mut self,
        session_id: &str,
        ttl: Option<Duration>,
        factory: F,
    ) -> Result<(String, bool)>
    where
        F: FnOnce() -> Result<B>,
    {
        if let Some(existing) = self.sessions.get(session_id) {
            if let Some(ttl) = ttl {
                if existing.lifetime() > ttl {
                    self.destroy(session_id).await;
                    return self
                        .create_with(Some(session_id.to_string()), false, factory)
                        .await;
                }
            }
            return Ok((session_id.to_string(), false));
        }
        self.create_with(Some(session_id.to_string()), false, factory)
            .await
    }

    pub async fn destroy(&mut self, session_id: &str) -> bool {
        if let Some(mut session) = self.sessions.remove(session_id) {
            BrowserHandle::shutdown(&mut session.browser).await;
            true
        } else {
            false
        }
    }

    pub fn session_ids(&self) -> Vec<String> {
        self.sessions.keys().cloned().collect()
    }
}
