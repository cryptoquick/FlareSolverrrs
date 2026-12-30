//! Mock PageSession tests for `_evil_logic` cookie reload and turnstile skip.
//! No Chromium.

use std::time::{Duration, Instant};

use flaresolver_browser::{
    build_post_data_url, evil_logic, set_human_pauses, CdpKey, ChallengeRequest, Cookie,
    HttpMethod, PageSession, Result, TURNSTILE_SELECTORS,
};
use serde_json::Value;

struct MockPage {
    navigations: Vec<String>,
    cookies: Vec<Cookie>,
    title: String,
    html: String,
    ua: String,
    turnstile_present: bool,
    /// Live DOM `.value` (Selenium get_attribute("value") property).
    live_value: String,
    pending_value: String,
    token_after_spaces: u32,
    spaces: u32,
    evaluations: Vec<String>,
    keys: Vec<CdpKey>,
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
        }
    }

    fn with_turnstile_html_empty_attr(mut self, pending: &str, after_spaces: u32) -> Self {
        self.turnstile_present = true;
        self.html = r#"<html><head><title>Example</title></head><body>
<input type="hidden" name="cf-turnstile-response" value="">
</body></html>"#
            .into();
        self.title = "Example".into();
        self.pending_value = pending.into();
        self.token_after_spaces = after_spaces;
        self.live_value = String::new();
        self
    }
}

impl PageSession for MockPage {
    async fn navigate(&mut self, url: &str) -> Result<()> {
        self.navigations.push(url.to_string());
        Ok(())
    }

    async fn title(&mut self) -> Result<String> {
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
            if self.token_after_spaces > 0 && self.spaces >= self.token_after_spaces {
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
        if TURNSTILE_SELECTORS.contains(&selector) || selector.contains("cf-turnstile-response") {
            return Ok(self.turnstile_present);
        }
        Ok(self
            .html
            .contains(selector.trim_start_matches('#').trim_start_matches('.')))
    }

    async fn evaluate(&mut self, expression: &str) -> Result<Value> {
        self.evaluations.push(expression.to_string());
        if expression.contains("cf-turnstile-response") && expression.contains("value") {
            if !self.turnstile_present {
                return Ok(Value::Null);
            }
            return Ok(Value::String(self.live_value.clone()));
        }
        Ok(Value::Null)
    }
}

fn cookie(name: &str, value: &str) -> Cookie {
    Cookie {
        name: name.into(),
        value: value.into(),
        domain: None,
        path: None,
        expires: None,
        http_only: None,
        secure: None,
        session: None,
        same_site: None,
    }
}

#[tokio::test]
async fn post_with_cookies_reloads_via_post_data_url_not_get() {
    let url = "https://example.com/submit";
    let post_data = "a=b";
    let expected = build_post_data_url(url, post_data);
    let mut page = MockPage::clean("Example");
    let mut req = ChallengeRequest::get(url);
    req.post_data = Some(post_data.into());
    req.cookies = vec![cookie("sid", "1")];
    req.max_timeout = Duration::from_secs(5);
    let out = evil_logic(&mut page, &req, HttpMethod::Post)
        .await
        .expect("POST cookie reload");
    assert_eq!(out.status, "ok");
    assert_eq!(
        page.navigations.len(),
        2,
        "initial POST plus cookie reload POST"
    );
    assert_eq!(page.navigations[0], expected);
    assert_eq!(
        page.navigations[1], expected,
        "cookie reload must call _post_request again, not GET req.url"
    );
    assert!(!page.navigations.iter().any(|u| u == url));
}

#[tokio::test]
async fn get_with_cookies_reloads_req_url() {
    let url = "https://example.com/page";
    let mut page = MockPage::clean("Example");
    let mut req = ChallengeRequest::get(url);
    req.cookies = vec![cookie("sid", "1")];
    req.max_timeout = Duration::from_secs(5);
    evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("GET cookie reload");
    assert_eq!(page.navigations, vec![url.to_string(), url.to_string()]);
}

#[tokio::test]
async fn tabs_till_verify_without_widget_does_not_timeout() {
    let url = "https://example.com/clean";
    let mut page = MockPage::clean("Example");
    let mut req = ChallengeRequest::get(url);
    req.tabs_till_verify = Some(3);
    req.max_timeout = Duration::from_millis(200);
    let start = Instant::now();
    let out = evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("absent turnstile must return Ok, not maxTimeout");
    assert!(
        start.elapsed() < Duration::from_millis(200),
        "must not wait out maxTimeout when no turnstile node"
    );
    assert_eq!(out.result.turnstile_token, None);
    assert!(page.keys.is_empty(), "no Tab/Space without a widget");
}

#[tokio::test]
async fn turnstile_token_comes_from_live_dom_value_not_html_attribute() {
    set_human_pauses(false);
    let url = "https://example.com/cf";
    let mut page = MockPage::clean("Example").with_turnstile_html_empty_attr("tok_live", 1);
    let mut req = ChallengeRequest::get(url);
    req.tabs_till_verify = Some(1);
    req.max_timeout = Duration::from_secs(3);
    let out = evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("live .value token");
    set_human_pauses(true);
    assert_eq!(out.result.turnstile_token.as_deref(), Some("tok_live"));
    assert!(
        page.evaluations
            .iter()
            .any(|e| e.contains("cf-turnstile-response") && e.contains("value")),
        "must Runtime.evaluate input.value, got {:?}",
        page.evaluations
    );
    assert!(
        page.html.contains("value=\"\""),
        "HTML attribute stays empty so source-parsing would fail"
    );
}

#[tokio::test]
async fn turnstile_injects_focus_helper_between_attempts() {
    set_human_pauses(false);
    let url = "https://example.com/cf";
    let mut page = MockPage::clean("Example").with_turnstile_html_empty_attr("tok_live", 2);
    let mut req = ChallengeRequest::get(url);
    req.tabs_till_verify = Some(1);
    req.max_timeout = Duration::from_secs(3);
    let out = evil_logic(&mut page, &req, HttpMethod::Get)
        .await
        .expect("token after second Space");
    set_human_pauses(true);
    assert_eq!(out.result.turnstile_token.as_deref(), Some("tok_live"));
    assert!(
        page.evaluations
            .iter()
            .any(|e| e.contains("__focus_helper")),
        "Python injects #__focus_helper between Tab/Space attempts, got {:?}",
        page.evaluations
    );
}
