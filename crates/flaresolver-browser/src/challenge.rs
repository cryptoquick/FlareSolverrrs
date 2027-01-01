//! Port of `_evil_logic`, `click_verify`, and `_resolve_turnstile_captcha`.

use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use serde_json::Value;

use crate::chrome::MEDIA_BLOCK_URLS;
use crate::config::{env_browser_wait_timeout_secs, env_disable_media};
use crate::detect::{
    access_denied_title, challenge_title, classify_html, PageClass, ACCESS_DENIED_SELECTORS,
    CHALLENGE_SELECTORS, TURNSTILE_SELECTORS,
};
use crate::error::{Error, Result};
use crate::page::PageSession;
use crate::post::build_post_data_url;
use crate::turnstile::{turnstile_key_sequence, CdpKey};
use crate::types::{ChallengeOutcome, ChallengeRequest, ChallengeSolution, HttpMethod};
use crate::ua::strip_headless_from_ua;

/// Count of `set_human_pauses(false)` without a matching re-enable.
/// A bool store is racy: the first parallel test to Drop would turn 5s
/// `click_verify` sleeps back on for the others (release sandbox timeout).
static HUMAN_PAUSE_DISABLES: AtomicU32 = AtomicU32::new(0);

/// Human-like sleeps in `click_verify` and the turnstile retry loop.
/// `on == false` increments a disable count; `on == true` decrements (saturating).
pub fn set_human_pauses(on: bool) {
    if on {
        HUMAN_PAUSE_DISABLES
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |n| {
                Some(n.saturating_sub(1))
            })
            .ok();
    } else {
        HUMAN_PAUSE_DISABLES.fetch_add(1, Ordering::SeqCst);
    }
}

fn human_pauses() -> bool {
    HUMAN_PAUSE_DISABLES.load(Ordering::SeqCst) == 0
}

/// Live DOM `.value` (Selenium `get_attribute("value")` is the property, not the HTML attribute).
pub const TURNSTILE_VALUE_JS: &str = concat!(
    r#"(function(){ var el = document.querySelector("input[name='cf-turnstile-response']"); "#,
    r#"return el ? el.value : null; })()"#
);

/// Injected between Tab/Space attempts when the token did not change.
/// Mirrors `flaresolverr_service.py` `_resolve_turnstile_captcha` (lines 307-321).
pub const FOCUS_HELPER_JS: &str = r#"
            let old = document.getElementById('__focus_helper');
            if (old) old.remove();

            let el = document.createElement('button');
            el.id = '__focus_helper';
            el.style.position = 'fixed';
            el.style.top = '0';
            el.style.left = '0';
            el.style.opacity = '0.01';
            el.style.pointerEvents = 'none';
            document.body.prepend(el);
            el.focus();
        "#;

pub async fn evil_logic<P: PageSession>(
    page: &mut P,
    req: &ChallengeRequest,
    method: HttpMethod,
) -> Result<ChallengeOutcome> {
    let timeout = req.max_timeout;
    let seconds = timeout.as_secs_f64();
    match tokio::time::timeout(timeout, evil_logic_inner(page, req, method)).await {
        Ok(r) => r,
        Err(_) => Err(Error::timeout_after(seconds)),
    }
}

async fn evil_logic_inner<P: PageSession>(
    page: &mut P,
    req: &ChallengeRequest,
    method: HttpMethod,
) -> Result<ChallengeOutcome> {
    let wait_timeout = Duration::from_secs(env_browser_wait_timeout_secs().max(1));
    let mut disable_media = env_disable_media();
    if let Some(v) = req.disable_media {
        disable_media = v;
    }
    if disable_media {
        let urls: Vec<String> = MEDIA_BLOCK_URLS.iter().map(|s| (*s).to_string()).collect();
        let _ = page.set_blocked_urls(&urls).await;
    }

    let mut turnstile_token = None;
    match method {
        HttpMethod::Post => {
            navigate_for_method(page, req, method).await?;
        }
        HttpMethod::Get => {
            if let Some(tabs) = req.tabs_till_verify {
                turnstile_token = resolve_turnstile_captcha(page, req, tabs).await?;
            } else {
                navigate_for_method(page, req, method).await?;
            }
        }
    }

    if !req.cookies.is_empty() {
        let now_names: Vec<String> = page.cookies().await?.into_iter().map(|c| c.name).collect();
        for c in &req.cookies {
            if now_names.iter().any(|n| n == &c.name) {
                let _ = page.delete_cookie(&c.name).await;
            }
            page.add_cookie(c).await?;
        }
        navigate_for_method(page, req, method).await?;
    }

    let html = page.page_source().await?;
    if matches!(classify_html(&html), PageClass::AccessDenied { .. })
        || access_denied_title(&page.title().await?).is_some()
        || selector_any(page, ACCESS_DENIED_SELECTORS).await?
    {
        return Err(Error::access_denied());
    }

    let challenge_found = challenge_is_present(page).await?;

    if challenge_found {
        loop {
            if wait_challenge_gone(page, wait_timeout).await? {
                break;
            }
            click_verify(page, 1).await?;
        }
        pause(wait_timeout).await;
    }

    if turnstile_token
        .as_ref()
        .map(|t| t.is_empty())
        .unwrap_or(true)
    {
        if let Some(token) = live_turnstile_value(page).await? {
            if !token.is_empty() {
                turnstile_token = Some(token);
            }
        }
    }

    let message = if challenge_found {
        "Challenge solved!"
    } else {
        "Challenge not detected!"
    };

    if let Some(secs) = req.wait_in_seconds {
        if secs > 0 && !req.return_only_cookies {
            pause(Duration::from_secs(secs)).await;
        }
    }

    let ua = strip_headless_from_ua(&page.user_agent().await?);
    let response = if req.return_only_cookies {
        None
    } else {
        Some(page.page_source().await?)
    };
    let screenshot = if req.return_screenshot {
        Some(page.screenshot_png_base64().await?)
    } else {
        None
    };
    let cookies = page.cookies().await?;
    Ok(ChallengeOutcome {
        status: "ok".into(),
        message: message.into(),
        result: ChallengeSolution {
            url: page.current_url().await?,
            status: 200,
            headers: serde_json::Map::new(),
            response,
            cookies,
            user_agent: ua,
            screenshot,
            turnstile_token,
        },
    })
}

async fn navigate_for_method<P: PageSession>(
    page: &mut P,
    req: &ChallengeRequest,
    method: HttpMethod,
) -> Result<()> {
    match method {
        HttpMethod::Post => {
            let data = req.post_data.as_deref().unwrap_or("");
            page.navigate(&build_post_data_url(&req.url, data)).await
        }
        HttpMethod::Get => page.navigate(&req.url).await,
    }
}

async fn selector_any<P: PageSession>(page: &mut P, selectors: &[&str]) -> Result<bool> {
    for s in selectors {
        if page.selector_present(s).await.unwrap_or(false) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Python checks title and selectors once after navigate, not a BROWSER_WAIT_TIMEOUT poll.
async fn challenge_is_present<P: PageSession>(page: &mut P) -> Result<bool> {
    let title = page.title().await.unwrap_or_default();
    if challenge_title(&title).is_some() {
        return Ok(true);
    }
    for selector in CHALLENGE_SELECTORS {
        if page.selector_present(selector).await.unwrap_or(false) {
            return Ok(true);
        }
    }
    Ok(false)
}

async fn wait_challenge_gone<P: PageSession>(page: &mut P, timeout: Duration) -> Result<bool> {
    let start = tokio::time::Instant::now();
    loop {
        let present = challenge_is_present(page).await?;
        if !present {
            return Ok(true);
        }
        // Tests disable human pauses; do not poll BROWSER_WAIT_TIMEOUT on wall time.
        if !human_pauses() || start.elapsed() >= timeout {
            return Ok(false);
        }
        pause(Duration::from_millis(50)).await;
    }
}

pub async fn click_verify<P: PageSession>(page: &mut P, num_tabs: u32) -> Result<()> {
    pause(jitter(5.0, 0.4)).await;
    for key in turnstile_key_sequence(num_tabs) {
        if key == CdpKey::Space {
            pause(jitter(1.0, 0.4)).await;
        }
        page.key_down_up(key).await?;
        if key == CdpKey::Tab {
            pause(jitter(0.1, 0.08)).await;
        }
    }
    pause(Duration::from_secs(2)).await;
    let _ = page
        .click_css("input[type='button'][value='Verify you are human']")
        .await;
    Ok(())
}

/// `_resolve_turnstile_captcha`: GET, then find_elements; if none, return None.
async fn resolve_turnstile_captcha<P: PageSession>(
    page: &mut P,
    req: &ChallengeRequest,
    tabs: u32,
) -> Result<Option<String>> {
    page.navigate(&req.url).await?;
    let present = page
        .selector_present(TURNSTILE_SELECTORS[0])
        .await
        .unwrap_or(false);
    if !present {
        return Ok(None);
    }
    get_turnstile_token(page, tabs, req.max_timeout).await
}

async fn get_turnstile_token<P: PageSession>(
    page: &mut P,
    tabs: u32,
    budget: Duration,
) -> Result<Option<String>> {
    let original = live_turnstile_value(page).await?.unwrap_or_default();
    let start = tokio::time::Instant::now();
    loop {
        if start.elapsed() > budget {
            return Err(Error::timeout_after(budget.as_secs_f64()));
        }
        click_verify(page, tabs).await?;
        let new = live_turnstile_value(page).await?.unwrap_or_default();
        if !new.is_empty() && new != original {
            return Ok(Some(new));
        }
        let _ = page.evaluate(FOCUS_HELPER_JS).await;
        pause(Duration::from_secs(1)).await;
    }
}

async fn live_turnstile_value<P: PageSession>(page: &mut P) -> Result<Option<String>> {
    let v = page.evaluate(TURNSTILE_VALUE_JS).await?;
    match v {
        Value::Null => Ok(None),
        Value::String(s) => Ok(Some(s)),
        other => Ok(Some(other.as_str().unwrap_or("").to_string())),
    }
}

async fn pause(d: Duration) {
    if d.is_zero() {
        return;
    }
    if human_pauses() {
        tokio::time::sleep(d).await;
    } else {
        tokio::task::yield_now().await;
    }
}

fn jitter(min: f64, extra: f64) -> Duration {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0) as f64;
    let u = (nanos % 10_000.0) / 10_000.0;
    Duration::from_secs_f64(min + u * extra)
}
