//! Mock `PageSession` tests for `_evil_logic` cookie reload, turnstile skip,
//! live `.value` token, and a single challenge snapshot. No Chromium.

use std::time::{Duration, Instant};

use flaresolver_browser::{
    build_post_data_url, evil_logic, set_human_pauses, CdpKey, ChallengeRequest, Cookie,
    HttpMethod, PageSession, Result, TURNSTILE_SELECTORS, TURNSTILE_VALUE_JS,
};
use serde_json::Value;

struct PauseOff;

impl PauseOff {
    fn enter() -> Self {
        set_human_pauses(false);
        Self
    }
}

impl Drop for PauseOff {
    fn drop(&mut self) {
        set_human_pauses(true);
    }
}

struct MockPage {
    navigations: Vec<String>,
    cookies: Vec<Cookie>,
    title: String,
    html: String,
    ua: String,
    turnstile_present: bool,
    live_value: String,
    pending_value: String,
    token_after_spaces: u32,
    spaces: u32,
    evaluations: Vec<String>,
    keys: Vec<CdpKey>,
    title_calls: u32,
    selector_present_calls: u32,
}

impl MockPage {
    fn clean(url_title: &str) -> Self {
        Self {
            navigations: Vec::new(),
            cookies: Vec::new(),
            title: url_title.into(),
            html: format!(
                "<html><head><title>{url_title}</title></head><body><p>ok</p></body></html>"
            ),
            ua: "Mozilla/5.0 Chrome/120.0.0.0".into(),
            turnstile_present: false,
            live_value: String::new(),
            pending_value: String::new(),
            token_after_spaces: 0,
            spaces: 0,
            evaluations: Vec::new(),
            keys: Vec::new(),
            title_calls: 0,
            selector_present_calls: 0,
        }
    }

    fn with_turnstile_html_empty_attr(mut self, pending: &str, after_spaces: u32) -> Self {
        self.turnstile_present = true;
        self.html = concat!(
            "<html><head><title>Example</title></head>",
            "<body><input name=\"cf-turnstile-response\" value=\"\"></body></html>"
        )
        .into();
        self.title = "Example".into();
        self.pending_value = pending.into();
        self.token_after_spaces = after_spaces;
        self
    }
}

impl PageSession for MockPage {
    async fn navigate(&mut self, url: &str) -> Result<()> {
        self.navigations.push(url.to_string());
        Ok(())
    }

    async fn title(&mut self) -> Result<String> {
        self.title_calls += 1;
        Ok(self.title.clone())
    }

    async fn page_source(&mut self) -> Result<String> {
        Ok(self.html.clone())
    }

    async fn current_url(&mut self) -> Result<String> {
        Ok(self
            .navigations
            .last()
            .cloned()
            .unwrap_or_else(|| "about:blank".into()))
    }

    async fn cookies(&mut self) -> Result<Vec<Cookie>> {
        Ok(self.cookies.clone())
    }

    async fn delete_cookie(&mut self, name: &str) -> Result<()> {
        self.cookies.retain(|c| c.name != name);
        Ok(())
    }

    async fn add_cookie(&mut self, cookie: &Cookie) -> Result<()> {
        self.cookies.push(cookie.clone());
        Ok(())
    }

    async fn set_blocked_urls(&mut self, _urls: &[String]) -> Result<()> {
        Ok(())
    }

    async fn key_down_up(&mut self, key: CdpKey) -> Result<()> {
        self.keys.push(key);
        if key == CdpKey::Space {
            self.spaces += 1;
            if self.spaces >= self.token_after_spaces && !self.pending_value.is_empty() {
                self.live_value = self.pending_value.clone();
            }
        }
        Ok(())
    }

    async fn click_css(&mut self, _selector: &str) -> Result<bool> {
        Ok(false)
    }

    async fn screenshot_png_base64(&mut self) -> Result<String> {
        Ok(String::new())
    }

    async fn user_agent(&mut self) -> Result<String> {
        Ok(self.ua.clone())
    }

    async fn selector_present(&mut self, selector: &str) -> Result<bool> {
        self.selector_present_calls += 1;
        if TURNSTILE_SELECTORS.contains(&selector) || selector.contains("cf-turnstile-response") {
            return Ok(self.turnstile_present);
        }
        Ok(false)
    }

    async fn evaluate(&mut self, expression: &str) -> Result<Value> {
        self.evaluations.push(expression.to_string());
        if expression.contains("cf-turnstile-response") && expression.contains(".value") {
            if self.live_value.is_empty() {
                Ok(Value::Null)
            } else {
                Ok(Value::String(self.live_value.clone()))
            }
        } else {
            Ok(Value::Null)
        }
    }
}

fn cookie(name: &str, value: &str) -> Cookie {
    Cookie {
        name: name.into(),
        value: value.into(),
        domain: Some("example.com".into()),
        path: Some("/".into()),
        expires: None,
        http_only: None,
        secure: None,
        session: None,
        same_site: None,
    }
}

#[tokio::test]
async fn post_with_cookies_second_navigate_is_data_url_form() {
    let _pauses = PauseOff::enter();
    let url = "https://example.com/login";
    let post_data = "user=alice&pass=secret";
    let mut page = MockPage::clean("Login");
    let mut req = ChallengeRequest::get(url);
    req.post_data = Some(post_data.into());
    req.cookies = vec![cookie("cf_clearance", "abc")];
    let _ = evil_logic(&mut page, &req, HttpMethod::Post)
        .await
        .expect("POST cookie reload");
    assert!(
        page.navigations.len() >= 2,
        "cookie reload must navigate twice, got {:?}",
        page.navigations
    );
    let expected = build_post_data_url(url, post_data);
    assert_eq!(
        page.navigations[0], expected,
        "POST first load is _post_request data-URL, not GET req.url"
    );
    assert_eq!(
        page.navigations[1], expected,
        "POST with cookies must reuse _post_request data-URL builder, not GET req.url"
    );
    assert!(
        page.navigations[1].starts_with("data:text/html"),
        "second navigate must be the data-URL form, got {:?}",
        page.navigations[1]
    );
    assert_ne!(page.navigations[1], url);
}

#[tokio::test]
async fn get_with_cookies_second_navigate_is_req_url() {
    let _pauses = PauseOff::enter();
    let url = "https://example.com/page";
    let mut page = MockPage::clean("Page");
    let mut req = ChallengeRequest::get(url);
    req.cookies = vec![cookie("session", "1")];
    let _ = evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("GET cookie reload");
    assert!(
        page.navigations.len() >= 2,
        "cookie reload must navigate twice, got {:?}",
        page.navigations
    );
    assert_eq!(page.navigations[0], url);
    assert_eq!(page.navigations[1], url);
    assert!(
        !page.navigations[1].starts_with("data:"),
        "GET cookie reload must not use a POST data URL"
    );
}

#[tokio::test]
async fn tabs_till_verify_without_turnstile_input_is_ok_token_none() {
    let _pauses = PauseOff::enter();
    let url = "https://example.com/clean";
    let mut page = MockPage::clean("Example Domain");
    let mut req = ChallengeRequest::get(url);
    req.tabs_till_verify = Some(2);
    req.max_timeout = Duration::from_secs(3);
    let start = Instant::now();
    let out = evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("missing turnstile widget must not timeout");
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_millis(500),
        "must not sit on maxTimeout when no widget exists, elapsed {elapsed:?}"
    );
    assert_eq!(out.result.turnstile_token, None);
    assert!(
        page.keys.is_empty(),
        "no Tab/Space when the widget is absent, got {:?}",
        page.keys
    );
}

#[tokio::test]
async fn turnstile_token_from_evaluate_live_value_not_page_source_attribute() {
    let _pauses = PauseOff::enter();
    let url = "https://example.com/cf";
    let mut page = MockPage::clean("Example").with_turnstile_html_empty_attr("tok_live", 1);
    let mut req = ChallengeRequest::get(url);
    req.tabs_till_verify = Some(1);
    req.max_timeout = Duration::from_secs(3);
    let out = evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("live .value token");
    assert_eq!(out.result.turnstile_token.as_deref(), Some("tok_live"));
    assert!(
        page.evaluations
            .iter()
            .any(|e| e.contains("cf-turnstile-response") && e.contains(".value")),
        "must Runtime.evaluate input.value, got {:?}",
        page.evaluations
    );
    assert!(
        page.evaluations.iter().any(|e| e == TURNSTILE_VALUE_JS
            || (e.contains("querySelector")
                && e.contains("cf-turnstile-response")
                && e.contains(".value"))),
        "token JS must read querySelector(...).value, got {:?}",
        page.evaluations
    );
    assert!(
        page.html.contains("value=\"\""),
        "HTML attribute stays empty so source-parsing would fail"
    );
}

#[tokio::test]
async fn turnstile_injects_focus_helper_between_attempts() {
    let _pauses = PauseOff::enter();
    let url = "https://example.com/cf";
    let mut page = MockPage::clean("Example").with_turnstile_html_empty_attr("tok_live", 2);
    let mut req = ChallengeRequest::get(url);
    req.tabs_till_verify = Some(1);
    req.max_timeout = Duration::from_secs(3);
    let out = evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("token after second Space");
    assert_eq!(out.result.turnstile_token.as_deref(), Some("tok_live"));
    assert!(
        page.evaluations
            .iter()
            .any(|e| e.contains("__focus_helper")),
        "Python injects #__focus_helper between Tab/Space attempts, got {:?}",
        page.evaluations
    );
}

#[tokio::test]
async fn clean_page_challenge_snapshot_once_does_not_poll_browser_wait_timeout() {
    let _pauses = PauseOff::enter();
    let url = "https://example.com/ok";
    let mut page = MockPage::clean("Example Domain");
    let req = ChallengeRequest::get(url);
    let start = Instant::now();
    let out = evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("clean page");
    let elapsed = start.elapsed();
    assert_eq!(out.status, "ok");
    assert!(
        elapsed < Duration::from_millis(500),
        "must not poll BROWSER_WAIT_TIMEOUT looking for a challenge, elapsed {elapsed:?}"
    );
    assert!(
        page.title_calls <= 4,
        "Python takes one title/selector pass after navigate, title_calls={}",
        page.title_calls
    );
    assert!(
        page.selector_present_calls <= 20,
        "one snapshot of challenge selectors, not a wait loop, selector_present_calls={}",
        page.selector_present_calls
    );
}
