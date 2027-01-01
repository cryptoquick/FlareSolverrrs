use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};
use std::time::Duration;

use serde_json::{json, Value};
use tokio::process::Command;

use crate::cdp::client::{wait_devtools_active_port, CdpClient};
use crate::chrome::{
    abort_failed_launch, block_on_in_drop, find_chrome_on_path, make_profile_dir,
    remove_profile_dir, shutdown_child_group, spawn_argv, LaunchCleanup, LaunchOptions, Xvfb,
    BROWSER_CLOSE_DROP_TIMEOUT,
};
use crate::config::{env_headless, should_start_xvfb};
use crate::error::{Error, ErrorKind, Result};
use crate::proxy::{proxy_launch, ProxyLaunch};
use crate::sessions::BrowserHandle;
use crate::turnstile::CdpKey;
use crate::types::Cookie;
use crate::ua::WEBDRIVER_STEALTH_SCRIPT;

static XVFB: OnceLock<Mutex<Option<Xvfb>>> = OnceLock::new();

fn ensure_xvfb() -> Result<()> {
    if !should_start_xvfb(env_headless(), cfg!(windows)) {
        return Ok(());
    }
    let slot = XVFB.get_or_init(|| Mutex::new(None));
    let mut g = slot.lock().unwrap();
    if g.is_none() {
        *g = Some(Xvfb::start()?);
    }
    Ok(())
}

pub struct Chromium {
    child: Option<tokio::process::Child>,
    pid: u32,
    user_data_dir: PathBuf,
    extension_dir: Option<PathBuf>,
    cdp: std::sync::Arc<CdpClient>,
    session_id: String,
    did_shutdown: bool,
}

impl Chromium {
    pub async fn launch(mut opts: LaunchOptions) -> Result<Self> {
        ensure_xvfb()?;
        let bin = find_chrome_on_path().ok_or_else(|| {
            Error::new(
                ErrorKind::ChromeNotFound,
                "Chrome / Chromium web browser not installed!",
            )
        })?;
        let user_data_dir = match opts.user_data_dir.take() {
            Some(p) => {
                std::fs::create_dir_all(&p)?;
                p
            }
            None => make_profile_dir()?,
        };
        let mut extension_dir = None;
        if let Some(proxy) = &opts.proxy {
            if let ProxyLaunch::Extension(files) = proxy_launch(proxy) {
                let dir = user_data_dir
                    .parent()
                    .unwrap_or(user_data_dir.as_path())
                    .join(format!("flaresolver-proxy-{}", uuid::Uuid::new_v4()));
                files.write_to(&dir)?;
                opts.proxy_extension_dir = Some(dir.clone());
                extension_dir = Some(dir);
            }
        }
        let mut cleanup = LaunchCleanup::new(user_data_dir.clone(), extension_dir.clone());
        let args = spawn_argv(&opts, &user_data_dir);
        let mut cmd = Command::new(&bin);
        cmd.args(&args)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .kill_on_drop(true);
        #[cfg(unix)]
        {
            cmd.process_group(0);
        }
        let mut child = cmd.spawn()?;
        let pid = child
            .id()
            .ok_or_else(|| Error::new(ErrorKind::ChromeNotFound, "chromium spawned without pid"))?;
        let (port, ws_path) =
            match wait_devtools_active_port(&user_data_dir, Duration::from_secs(15)).await {
                Ok(v) => v,
                Err(e) => {
                    return Err(fail_after_spawn(
                        pid,
                        &mut child,
                        &user_data_dir,
                        extension_dir.as_deref(),
                        &mut cleanup,
                        e,
                    ));
                }
            };
        let ws_url = if ws_path.starts_with('/') {
            format!("ws://127.0.0.1:{port}{ws_path}")
        } else {
            format!("ws://127.0.0.1:{port}/{ws_path}")
        };
        let cdp = match CdpClient::connect(&ws_url).await {
            Ok(c) => c,
            Err(e) => {
                return Err(fail_after_spawn(
                    pid,
                    &mut child,
                    &user_data_dir,
                    extension_dir.as_deref(),
                    &mut cleanup,
                    e,
                ));
            }
        };
        let session_id = match attach_page(&cdp).await {
            Ok(s) => s,
            Err(e) => {
                return Err(fail_after_spawn(
                    pid,
                    &mut child,
                    &user_data_dir,
                    extension_dir.as_deref(),
                    &mut cleanup,
                    e,
                ));
            }
        };
        if let Err(e) = enable_domains(&cdp, &session_id).await {
            return Err(fail_after_spawn(
                pid,
                &mut child,
                &user_data_dir,
                extension_dir.as_deref(),
                &mut cleanup,
                e,
            ));
        }
        if let Err(e) = cdp
            .call(
                "Page.addScriptToEvaluateOnNewDocument",
                json!({ "source": WEBDRIVER_STEALTH_SCRIPT }),
                Some(&session_id),
            )
            .await
        {
            return Err(fail_after_spawn(
                pid,
                &mut child,
                &user_data_dir,
                extension_dir.as_deref(),
                &mut cleanup,
                e,
            ));
        }
        if let Some(ua) = &opts.user_agent {
            let _ = cdp
                .call(
                    "Emulation.setUserAgentOverride",
                    json!({ "userAgent": ua }),
                    Some(&session_id),
                )
                .await;
        }
        cleanup.disarm();
        Ok(Self {
            child: Some(child),
            pid,
            user_data_dir,
            extension_dir,
            cdp,
            session_id,
            did_shutdown: false,
        })
    }

    pub async fn shutdown(&mut self) -> Result<()> {
        self.shutdown_sequence_async().await
    }

    async fn shutdown_sequence_async(&mut self) -> Result<()> {
        if self.did_shutdown {
            return Ok(());
        }
        self.did_shutdown = true;
        let _ = self.cdp.call("Browser.close", json!({}), None).await;
        self.signal_stop();
        self.remove_dirs();
        Ok(())
    }

    fn shutdown_sequence_sync(&mut self) {
        if self.did_shutdown {
            return;
        }
        self.did_shutdown = true;
        let cdp = self.cdp.clone();
        // Same order as drop_shutdown_run / DROP_SEQUENCE: wait for
        // Browser.close (short timeout), then SIGTERM/SIGKILL, then profile.
        block_on_in_drop(
            async move {
                let _ = cdp.call("Browser.close", json!({}), None).await;
            },
            BROWSER_CLOSE_DROP_TIMEOUT,
        );
        self.signal_stop();
        self.remove_dirs();
    }

    fn signal_stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let pid = child.id().unwrap_or(self.pid);
            shutdown_child_group(pid, || child.try_wait().ok().flatten().is_some());
            let _ = child.start_kill();
        } else {
            crate::chrome::kill_process_group(self.pid);
        }
    }

    fn remove_dirs(&self) {
        remove_profile_dir(&self.user_data_dir);
        if let Some(ext) = &self.extension_dir {
            remove_profile_dir(ext);
        }
    }

    async fn eval(&self, expression: &str) -> Result<Value> {
        let r = self
            .cdp
            .call(
                "Runtime.evaluate",
                json!({
                    "expression": expression,
                    "returnByValue": true,
                    "awaitPromise": true,
                }),
                Some(&self.session_id),
            )
            .await?;
        if r.get("exceptionDetails").is_some() {
            return Err(Error::new(
                ErrorKind::Cdp,
                r["exceptionDetails"].to_string(),
            ));
        }
        Ok(r.get("result")
            .and_then(|r| r.get("value"))
            .cloned()
            .unwrap_or(Value::Null))
    }

    async fn wait_ready(&self) -> Result<()> {
        let start = tokio::time::Instant::now();
        loop {
            if start.elapsed() > Duration::from_secs(30) {
                return Err(Error::new(ErrorKind::Timeout, "page load timeout"));
            }
            let state = self
                .eval("document.readyState")
                .await
                .ok()
                .and_then(|v| v.as_str().map(|s| s.to_string()));
            if state.as_deref() == Some("complete") {
                return Ok(());
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    }
}

impl Drop for Chromium {
    fn drop(&mut self) {
        self.shutdown_sequence_sync();
    }
}

impl BrowserHandle for Chromium {
    async fn shutdown(&mut self) {
        let _ = self.shutdown_sequence_async().await;
    }

    fn shutdown_sequence(&mut self) {
        self.shutdown_sequence_sync();
    }
}

fn fail_after_spawn(
    pid: u32,
    child: &mut tokio::process::Child,
    user_data_dir: &Path,
    extension_dir: Option<&Path>,
    cleanup: &mut LaunchCleanup,
    err: Error,
) -> Error {
    shutdown_child_group(pid, || child.try_wait().ok().flatten().is_some());
    let _ = child.start_kill();
    abort_failed_launch(user_data_dir, extension_dir);
    cleanup.disarm();
    err
}

async fn attach_page(cdp: &CdpClient) -> Result<String> {
    let targets = cdp.call("Target.getTargets", json!({}), None).await?;
    let mut target_id = targets
        .get("targetInfos")
        .and_then(|t| t.as_array())
        .into_iter()
        .flatten()
        .find(|t| t.get("type").and_then(|x| x.as_str()) == Some("page"))
        .and_then(|t| {
            t.get("targetId")
                .and_then(|x| x.as_str())
                .map(|s| s.to_string())
        });
    if target_id.is_none() {
        let created = cdp
            .call("Target.createTarget", json!({ "url": "about:blank" }), None)
            .await?;
        target_id = created
            .get("targetId")
            .and_then(|x| x.as_str())
            .map(|s| s.to_string());
    }
    let target_id = target_id.ok_or_else(|| Error::new(ErrorKind::Cdp, "no page target"))?;
    let attached = cdp
        .call(
            "Target.attachToTarget",
            json!({ "targetId": target_id, "flatten": true }),
            None,
        )
        .await?;
    attached
        .get("sessionId")
        .and_then(|s| s.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| Error::new(ErrorKind::Cdp, "attachToTarget missing sessionId"))
}

async fn enable_domains(cdp: &CdpClient, session_id: &str) -> Result<()> {
    for method in [
        "Page.enable",
        "Runtime.enable",
        "Network.enable",
        "DOM.enable",
    ] {
        cdp.call(method, json!({}), Some(session_id)).await?;
    }
    Ok(())
}

pub trait PageSession: Send {
    fn navigate(&mut self, url: &str) -> impl std::future::Future<Output = Result<()>> + Send;
    fn title(&mut self) -> impl std::future::Future<Output = Result<String>> + Send;
    fn page_source(&mut self) -> impl std::future::Future<Output = Result<String>> + Send;
    fn current_url(&mut self) -> impl std::future::Future<Output = Result<String>> + Send;
    fn cookies(&mut self) -> impl std::future::Future<Output = Result<Vec<Cookie>>> + Send;
    fn delete_cookie(&mut self, name: &str)
        -> impl std::future::Future<Output = Result<()>> + Send;
    fn add_cookie(
        &mut self,
        cookie: &Cookie,
    ) -> impl std::future::Future<Output = Result<()>> + Send;
    fn set_blocked_urls(
        &mut self,
        urls: &[String],
    ) -> impl std::future::Future<Output = Result<()>> + Send;
    fn key_down_up(&mut self, key: CdpKey) -> impl std::future::Future<Output = Result<()>> + Send;
    fn click_css(
        &mut self,
        selector: &str,
    ) -> impl std::future::Future<Output = Result<bool>> + Send;
    fn screenshot_png_base64(&mut self)
        -> impl std::future::Future<Output = Result<String>> + Send;
    fn user_agent(&mut self) -> impl std::future::Future<Output = Result<String>> + Send;
    fn selector_present(
        &mut self,
        selector: &str,
    ) -> impl std::future::Future<Output = Result<bool>> + Send;
    fn evaluate(
        &mut self,
        expression: &str,
    ) -> impl std::future::Future<Output = Result<serde_json::Value>> + Send;
}

impl PageSession for Chromium {
    async fn navigate(&mut self, url: &str) -> Result<()> {
        self.cdp
            .call(
                "Page.navigate",
                json!({ "url": url }),
                Some(&self.session_id),
            )
            .await?;
        self.wait_ready().await?;
        if url.starts_with("data:") {
            let start = tokio::time::Instant::now();
            while start.elapsed() < Duration::from_secs(30) {
                let loc = self.current_url().await?;
                if !loc.starts_with("data:") {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            let _ = self.wait_ready().await;
        }
        Ok(())
    }

    async fn title(&mut self) -> Result<String> {
        Ok(self
            .eval("document.title")
            .await?
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    async fn page_source(&mut self) -> Result<String> {
        Ok(self
            .eval("document.documentElement ? document.documentElement.outerHTML : ''")
            .await?
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    async fn current_url(&mut self) -> Result<String> {
        Ok(self
            .eval("location.href")
            .await?
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    async fn cookies(&mut self) -> Result<Vec<Cookie>> {
        let r = self
            .cdp
            .call("Network.getAllCookies", json!({}), Some(&self.session_id))
            .await?;
        let mut out = Vec::new();
        if let Some(arr) = r.get("cookies").and_then(|c| c.as_array()) {
            for c in arr {
                out.push(Cookie {
                    name: c
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    value: c
                        .get("value")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string(),
                    domain: c
                        .get("domain")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    path: c
                        .get("path")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                    expires: c.get("expires").and_then(|v| v.as_f64()),
                    http_only: c.get("httpOnly").and_then(|v| v.as_bool()),
                    secure: c.get("secure").and_then(|v| v.as_bool()),
                    session: c.get("session").and_then(|v| v.as_bool()),
                    same_site: c
                        .get("sameSite")
                        .and_then(|v| v.as_str())
                        .map(|s| s.to_string()),
                });
            }
        }
        Ok(out)
    }

    async fn delete_cookie(&mut self, name: &str) -> Result<()> {
        let _ = self
            .cdp
            .call(
                "Network.deleteCookies",
                json!({ "name": name }),
                Some(&self.session_id),
            )
            .await;
        Ok(())
    }

    async fn add_cookie(&mut self, cookie: &Cookie) -> Result<()> {
        let mut params = json!({
            "name": cookie.name,
            "value": cookie.value,
        });
        if let Some(d) = &cookie.domain {
            params["domain"] = json!(d);
        }
        if let Some(p) = &cookie.path {
            params["path"] = json!(p);
        }
        if let Some(e) = cookie.expires {
            params["expires"] = json!(e);
        }
        if let Some(h) = cookie.http_only {
            params["httpOnly"] = json!(h);
        }
        if let Some(s) = cookie.secure {
            params["secure"] = json!(s);
        }
        if let Some(s) = &cookie.same_site {
            params["sameSite"] = json!(s);
        }
        self.cdp
            .call("Network.setCookie", params, Some(&self.session_id))
            .await?;
        Ok(())
    }

    async fn set_blocked_urls(&mut self, urls: &[String]) -> Result<()> {
        self.cdp
            .call(
                "Network.setBlockedURLs",
                json!({ "urls": urls }),
                Some(&self.session_id),
            )
            .await?;
        Ok(())
    }

    async fn key_down_up(&mut self, key: CdpKey) -> Result<()> {
        let params_down = json!({
            "type": "keyDown",
            "key": key.key_name(),
            "code": key.code(),
            "windowsVirtualKeyCode": key.windows_virtual_key_code(),
            "nativeVirtualKeyCode": key.windows_virtual_key_code(),
        });
        let mut params_up = params_down.clone();
        params_up["type"] = json!("keyUp");
        self.cdp
            .call(
                "Input.dispatchKeyEvent",
                params_down,
                Some(&self.session_id),
            )
            .await?;
        self.cdp
            .call("Input.dispatchKeyEvent", params_up, Some(&self.session_id))
            .await?;
        Ok(())
    }

    async fn click_css(&mut self, selector: &str) -> Result<bool> {
        let sel = serde_json::to_string(selector)?;
        let expr = format!(
            "(function(){{ var el = document.querySelector({sel}); if (!el) return false; el.click(); return true; }})()"
        );
        Ok(self.eval(&expr).await?.as_bool().unwrap_or(false))
    }

    async fn screenshot_png_base64(&mut self) -> Result<String> {
        let r = self
            .cdp
            .call(
                "Page.captureScreenshot",
                json!({ "format": "png" }),
                Some(&self.session_id),
            )
            .await?;
        Ok(r.get("data")
            .and_then(|d| d.as_str())
            .unwrap_or("")
            .to_string())
    }

    async fn user_agent(&mut self) -> Result<String> {
        Ok(self
            .eval("navigator.userAgent")
            .await?
            .as_str()
            .unwrap_or("")
            .to_string())
    }

    async fn selector_present(&mut self, selector: &str) -> Result<bool> {
        let sel = serde_json::to_string(selector)?;
        let expr = format!("document.querySelector({sel}) !== null");
        Ok(self.eval(&expr).await?.as_bool().unwrap_or(false))
    }

    async fn evaluate(&mut self, expression: &str) -> Result<serde_json::Value> {
        self.eval(expression).await
    }
}
