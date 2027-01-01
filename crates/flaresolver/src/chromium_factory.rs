//! Adapter from `BrowserFactory` to `flaresolver-browser` (Chromium CDP).
//! Protocol DTOs and browser types differ; mapping lives here, not in the browser crate.
//! CHROME_PATH, HEADLESS, DISABLE_MEDIA, CHROME_NO_SANDBOX, LANG, and
//! BROWSER_WAIT_TIMEOUT are read by flaresolver-browser at spawn / challenge time.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use flaresolver_browser::{
    evil_logic, strip_headless_from_ua, ChallengeOutcome, ChallengeRequest, Chromium,
    Cookie as BrowserCookie, HttpMethod, LaunchOptions, PageSession, ProxyConfig,
};
use flaresolver_protocol::{
    ChallengeResolution, ChallengeResolutionResult, Cookie as ProtocolCookie, Proxy, V1Request,
};
use serde_json::Value;
use tokio::sync::Mutex as AsyncMutex;

use crate::config::Config;
use crate::factory::{BoxFut, BrowserFactory, SolveMethod, DEFAULT_USER_AGENT};

#[derive(Clone)]
pub struct ChromiumBrowserFactory {
    inner: Arc<Inner>,
}

struct Inner {
    sessions: AsyncMutex<HashMap<String, Arc<AsyncMutex<Chromium>>>>,
    user_agent: std::sync::Mutex<String>,
    lang: Option<String>,
}

impl ChromiumBrowserFactory {
    pub fn from_config(config: &Config) -> Self {
        Self {
            inner: Arc::new(Inner {
                sessions: AsyncMutex::new(HashMap::new()),
                user_agent: std::sync::Mutex::new(DEFAULT_USER_AGENT.to_string()),
                lang: config.lang.clone(),
            }),
        }
    }
}

impl Inner {
    fn launch_options(&self, proxy: Option<&Proxy>) -> LaunchOptions {
        let mut opts = LaunchOptions::from_env();
        if let Some(lang) = &self.lang {
            opts.lang = Some(lang.clone());
        }
        if let Some(p) = proxy {
            opts.proxy = Some(to_proxy_config(p));
        }
        opts
    }

    fn cache_user_agent(&self, ua: &str) {
        let stripped = strip_headless_from_ua(ua);
        if let Ok(mut slot) = self.user_agent.lock() {
            *slot = stripped;
        }
    }

    async fn ensure_session(
        &self,
        id: &str,
        proxy: Option<&Proxy>,
    ) -> Result<Arc<AsyncMutex<Chromium>>, String> {
        {
            let map = self.sessions.lock().await;
            if let Some(existing) = map.get(id) {
                return Ok(existing.clone());
            }
        }
        let mut chrome = Chromium::launch(self.launch_options(proxy))
            .await
            .map_err(map_browser_err)?;
        if let Ok(ua) = chrome.user_agent().await {
            self.cache_user_agent(&ua);
        }
        let arc = Arc::new(AsyncMutex::new(chrome));
        let mut map = self.sessions.lock().await;
        if let Some(existing) = map.get(id) {
            let existing = existing.clone();
            drop(map);
            let mut extra = arc.lock().await;
            let _ = extra.shutdown().await;
            return Ok(existing);
        }
        map.insert(id.to_string(), arc.clone());
        Ok(arc)
    }

    async fn quit_session(&self, id: &str) -> Result<(), String> {
        let chrome = {
            let mut map = self.sessions.lock().await;
            map.remove(id)
        };
        if let Some(chrome) = chrome {
            let mut g = chrome.lock().await;
            g.shutdown().await.map_err(map_browser_err)?;
        }
        Ok(())
    }

    async fn solve_inner(
        &self,
        session_id: Option<&str>,
        req: &V1Request,
        method: SolveMethod,
    ) -> Result<ChallengeResolution, String> {
        let creq = challenge_request(req)?;
        let http = http_method(method);
        let outcome = match session_id {
            Some(id) => {
                let chrome = self.ensure_session(id, req.proxy.as_ref()).await?;
                let mut g = chrome.lock().await;
                evil_logic(&mut *g, &creq, http)
                    .await
                    .map_err(map_browser_err)?
            }
            None => {
                let mut chrome = Chromium::launch(self.launch_options(req.proxy.as_ref()))
                    .await
                    .map_err(map_browser_err)?;
                let result = evil_logic(&mut chrome, &creq, http).await;
                let _ = chrome.shutdown().await;
                result.map_err(map_browser_err)?
            }
        };
        self.cache_user_agent(&outcome.result.user_agent);
        Ok(to_resolution(outcome, req.return_only_cookies()))
    }
}

impl BrowserFactory for ChromiumBrowserFactory {
    fn user_agent(&self) -> String {
        self.inner
            .user_agent
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
    }

    fn launch(&self, session_id: &str, proxy: Option<&Proxy>) -> BoxFut<Result<(), String>> {
        let id = session_id.to_string();
        let proxy = proxy.cloned();
        let inner = self.inner.clone();
        Box::pin(async move {
            inner.ensure_session(&id, proxy.as_ref()).await?;
            Ok(())
        })
    }

    fn quit(&self, session_id: &str) -> BoxFut<Result<(), String>> {
        let id = session_id.to_string();
        let inner = self.inner.clone();
        Box::pin(async move { inner.quit_session(&id).await })
    }

    fn solve(
        &self,
        session_id: Option<&str>,
        req: &V1Request,
        method: SolveMethod,
    ) -> BoxFut<Result<ChallengeResolution, String>> {
        let sid = session_id.map(str::to_string);
        let req = req.clone();
        let inner = self.inner.clone();
        Box::pin(async move { inner.solve_inner(sid.as_deref(), &req, method).await })
    }
}

fn http_method(method: SolveMethod) -> HttpMethod {
    match method {
        SolveMethod::Get => HttpMethod::Get,
        SolveMethod::Post => HttpMethod::Post,
    }
}

fn to_proxy_config(proxy: &Proxy) -> ProxyConfig {
    ProxyConfig {
        url: proxy.url.clone(),
        username: proxy.username.clone(),
        password: proxy.password.clone(),
    }
}

fn to_browser_cookie(cookie: &ProtocolCookie) -> BrowserCookie {
    BrowserCookie {
        name: cookie.name.clone(),
        value: cookie.value.clone(),
        domain: cookie.domain.clone(),
        path: cookie.path.clone(),
        expires: cookie.expires.or(cookie.expiry),
        http_only: cookie.http_only,
        secure: cookie.secure,
        session: cookie.session,
        same_site: cookie.same_site.clone(),
    }
}

fn from_browser_cookie(cookie: BrowserCookie) -> ProtocolCookie {
    ProtocolCookie {
        name: cookie.name,
        value: cookie.value,
        domain: cookie.domain,
        path: cookie.path,
        expires: cookie.expires,
        expiry: None,
        size: None,
        http_only: cookie.http_only,
        secure: cookie.secure,
        session: cookie.session,
        same_site: cookie.same_site,
    }
}

fn pos_u64(v: Option<i64>) -> Option<u64> {
    v.filter(|n| *n > 0).map(|n| n as u64)
}

fn pos_u32(v: Option<i64>) -> Option<u32> {
    v.filter(|n| *n > 0).map(|n| n as u32)
}

fn challenge_request(req: &V1Request) -> Result<ChallengeRequest, String> {
    let url = req
        .url
        .clone()
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "Request parameter 'url' is mandatory.".to_string())?;
    Ok(ChallengeRequest {
        url,
        post_data: req.post_data.clone(),
        cookies: req
            .cookies
            .as_deref()
            .unwrap_or(&[])
            .iter()
            .map(to_browser_cookie)
            .collect(),
        max_timeout: Duration::from_millis(req.effective_max_timeout_ms()),
        return_only_cookies: req.return_only_cookies(),
        return_screenshot: req.return_screenshot(),
        wait_in_seconds: pos_u64(req.wait_in_seconds),
        disable_media: req.disable_media,
        tabs_till_verify: pos_u32(req.tabs_till_verify),
    })
}

fn to_resolution(out: ChallengeOutcome, return_only_cookies: bool) -> ChallengeResolution {
    let mut headers = Some(Value::Object(out.result.headers));
    let mut response = out.result.response;
    if return_only_cookies {
        headers = None;
        response = None;
    }
    ChallengeResolution {
        status: Some(out.status),
        message: Some(out.message),
        result: Some(ChallengeResolutionResult {
            url: Some(out.result.url),
            status: Some(i64::from(out.result.status)),
            headers,
            response,
            cookies: Some(
                out.result
                    .cookies
                    .into_iter()
                    .map(from_browser_cookie)
                    .collect(),
            ),
            user_agent: Some(out.result.user_agent),
            screenshot: out.result.screenshot,
            turnstile_token: out.result.turnstile_token,
        }),
    }
}

fn map_browser_err(err: flaresolver_browser::Error) -> String {
    let s = err.to_string();
    s.strip_prefix("Error solving the challenge. ")
        .unwrap_or(&s)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use flaresolver_protocol::STATUS_OK;

    #[test]
    fn from_config_does_not_spawn() {
        let factory = ChromiumBrowserFactory::from_config(&Config::default());
        assert!(factory.user_agent().contains("Chrome/"));
    }

    #[test]
    fn proxy_maps_url_and_auth() {
        let p = Proxy {
            url: "http://127.0.0.1:8888".into(),
            username: Some("u".into()),
            password: Some("p".into()),
        };
        let cfg = to_proxy_config(&p);
        assert_eq!(cfg.url, "http://127.0.0.1:8888");
        assert_eq!(cfg.username.as_deref(), Some("u"));
        assert_eq!(cfg.password.as_deref(), Some("p"));
    }

    #[test]
    fn cookie_expiry_fills_expires() {
        let proto = ProtocolCookie {
            name: "n".into(),
            value: "v".into(),
            expiry: Some(9.0),
            ..ProtocolCookie::default()
        };
        assert_eq!(to_browser_cookie(&proto).expires, Some(9.0));
    }

    #[test]
    fn cookie_expires_wins_over_expiry() {
        let proto = ProtocolCookie {
            name: "n".into(),
            value: "v".into(),
            expires: Some(1.0),
            expiry: Some(2.0),
            ..ProtocolCookie::default()
        };
        assert_eq!(to_browser_cookie(&proto).expires, Some(1.0));
    }

    #[test]
    fn wait_and_tabs_zero_are_none() {
        let req = V1Request {
            url: Some("https://example.com".into()),
            wait_in_seconds: Some(0),
            tabs_till_verify: Some(0),
            ..V1Request::default()
        };
        let c = challenge_request(&req).unwrap();
        assert!(c.wait_in_seconds.is_none());
        assert!(c.tabs_till_verify.is_none());
        assert_eq!(c.max_timeout, Duration::from_millis(60_000));
    }

    #[test]
    fn solve_method_maps_http_method() {
        assert_eq!(http_method(SolveMethod::Get), HttpMethod::Get);
        assert_eq!(http_method(SolveMethod::Post), HttpMethod::Post);
    }

    #[test]
    fn resolution_clears_body_when_cookies_only() {
        let out = ChallengeOutcome {
            status: STATUS_OK.to_string(),
            message: "Challenge not detected!".into(),
            result: flaresolver_browser::ChallengeSolution {
                url: "https://example.com".into(),
                status: 200,
                headers: serde_json::Map::new(),
                response: Some("<html></html>".into()),
                cookies: Vec::new(),
                user_agent: "Chrome/120".into(),
                screenshot: None,
                turnstile_token: None,
            },
        };
        let res = to_resolution(out, true);
        let result = res.result.unwrap();
        assert!(result.headers.is_none());
        assert!(result.response.is_none());
        assert_eq!(result.status, Some(200));
    }

    #[test]
    fn timeout_prefix_is_stripped_for_wrap_challenge_error() {
        let err = flaresolver_browser::Error::timeout_after(60.0);
        assert_eq!(map_browser_err(err), "Timeout after 60 seconds.");
    }

    #[test]
    fn launch_options_overlay_lang_and_proxy() {
        let factory = ChromiumBrowserFactory::from_config(&Config {
            lang: Some("es-ES".into()),
            ..Config::default()
        });
        let proxy = Proxy {
            url: "socks5://127.0.0.1:1080".into(),
            username: None,
            password: None,
        };
        let opts = factory.inner.launch_options(Some(&proxy));
        assert_eq!(opts.lang.as_deref(), Some("es-ES"));
        assert_eq!(
            opts.proxy.as_ref().map(|p| p.url.as_str()),
            Some("socks5://127.0.0.1:1080")
        );
    }
}
