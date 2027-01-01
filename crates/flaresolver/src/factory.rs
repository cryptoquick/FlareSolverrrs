//! Browser factory used by the API crate.
//! Hermetic tests inject `FakeBrowserFactory`. The binary uses `ChromiumBrowserFactory`.

use std::collections::HashSet;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use flaresolver_protocol::{
    ChallengeResolution, ChallengeResolutionResult, Proxy, V1Request, MSG_CHALLENGE_NOT_DETECTED,
    STATUS_OK,
};
use serde_json::json;

pub const DEFAULT_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36";

pub type BoxFut<T> = Pin<Box<dyn Future<Output = T> + Send>>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolveMethod {
    Get,
    Post,
}

pub trait BrowserFactory: Send + Sync {
    fn user_agent(&self) -> String;

    fn launch(&self, session_id: &str, proxy: Option<&Proxy>) -> BoxFut<Result<(), String>>;

    fn quit(&self, session_id: &str) -> BoxFut<Result<(), String>>;

    fn solve(
        &self,
        session_id: Option<&str>,
        req: &V1Request,
        method: SolveMethod,
    ) -> BoxFut<Result<ChallengeResolution, String>>;
}

struct FakeInner {
    launched: Mutex<HashSet<String>>,
    last_request: Mutex<Option<V1Request>>,
    last_proxy: Mutex<Option<Proxy>>,
}

#[derive(Clone)]
pub struct FakeBrowserFactory {
    pub delay: Duration,
    pub user_agent: String,
    inner: Arc<FakeInner>,
}

impl Default for FakeBrowserFactory {
    fn default() -> Self {
        Self {
            delay: Duration::ZERO,
            user_agent: DEFAULT_USER_AGENT.to_string(),
            inner: Arc::new(FakeInner {
                launched: Mutex::new(HashSet::new()),
                last_request: Mutex::new(None),
                last_proxy: Mutex::new(None),
            }),
        }
    }
}

impl FakeBrowserFactory {
    /// Hermetic tests set delay this way; struct update would require a public `inner`.
    pub fn with_delay(delay: Duration) -> Self {
        Self {
            delay,
            ..Self::default()
        }
    }

    pub fn last_request(&self) -> Option<V1Request> {
        self.inner.last_request.lock().expect("mutex").clone()
    }

    pub fn last_proxy(&self) -> Option<Proxy> {
        self.inner.last_proxy.lock().expect("mutex").clone()
    }

    pub fn launched_ids(&self) -> Vec<String> {
        self.inner
            .launched
            .lock()
            .expect("mutex")
            .iter()
            .cloned()
            .collect()
    }
}

impl BrowserFactory for FakeBrowserFactory {
    fn user_agent(&self) -> String {
        self.user_agent.clone()
    }

    fn launch(&self, session_id: &str, proxy: Option<&Proxy>) -> BoxFut<Result<(), String>> {
        let id = session_id.to_string();
        let proxy = proxy.cloned();
        let inner = self.inner.clone();
        Box::pin(async move {
            if let Some(p) = proxy {
                *inner.last_proxy.lock().expect("mutex") = Some(p);
            }
            inner.launched.lock().expect("mutex").insert(id);
            Ok(())
        })
    }

    fn quit(&self, session_id: &str) -> BoxFut<Result<(), String>> {
        let id = session_id.to_string();
        let inner = self.inner.clone();
        Box::pin(async move {
            inner.launched.lock().expect("mutex").remove(&id);
            Ok(())
        })
    }

    fn solve(
        &self,
        _session_id: Option<&str>,
        req: &V1Request,
        _method: SolveMethod,
    ) -> BoxFut<Result<ChallengeResolution, String>> {
        let req = req.clone();
        let delay = self.delay;
        let user_agent = self.user_agent.clone();
        let inner = self.inner.clone();
        Box::pin(async move {
            *inner.last_request.lock().expect("mutex") = Some(req.clone());
            if let Some(p) = &req.proxy {
                *inner.last_proxy.lock().expect("mutex") = Some(p.clone());
            }
            if !delay.is_zero() {
                tokio::time::sleep(delay).await;
            }
            if let Some(wait) = req.wait_in_seconds.filter(|s| *s > 0) {
                tokio::time::sleep(Duration::from_secs(wait as u64)).await;
            }

            let mut result = ChallengeResolutionResult {
                url: req.url.clone(),
                status: Some(200),
                headers: Some(json!({})),
                response: Some("<html></html>".into()),
                cookies: Some(Vec::new()),
                user_agent: Some(user_agent),
                screenshot: None,
                turnstile_token: None,
            };
            if req.return_only_cookies() {
                result.headers = None;
                result.response = None;
            }
            if req.return_screenshot() {
                result.screenshot = Some(String::new());
            }
            Ok(ChallengeResolution {
                status: Some(STATUS_OK.to_string()),
                message: Some(MSG_CHALLENGE_NOT_DETECTED.to_string()),
                result: Some(result),
            })
        })
    }
}
