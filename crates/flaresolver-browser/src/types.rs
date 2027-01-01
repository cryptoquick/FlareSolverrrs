use std::time::Duration;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    Get,
    Post,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Cookie {
    pub name: String,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<f64>,
    #[serde(default, rename = "httpOnly", skip_serializing_if = "Option::is_none")]
    pub http_only: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secure: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<bool>,
    #[serde(default, rename = "sameSite", skip_serializing_if = "Option::is_none")]
    pub same_site: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ChallengeRequest {
    pub url: String,
    pub post_data: Option<String>,
    pub cookies: Vec<Cookie>,
    pub max_timeout: Duration,
    pub return_only_cookies: bool,
    pub return_screenshot: bool,
    pub wait_in_seconds: Option<u64>,
    pub disable_media: Option<bool>,
    pub tabs_till_verify: Option<u32>,
}

impl ChallengeRequest {
    pub fn get(url: impl Into<String>) -> Self {
        Self {
            url: url.into(),
            post_data: None,
            cookies: Vec::new(),
            max_timeout: Duration::from_millis(60000),
            return_only_cookies: false,
            return_screenshot: false,
            wait_in_seconds: None,
            disable_media: None,
            tabs_till_verify: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChallengeSolution {
    pub url: String,
    pub status: u16,
    pub headers: serde_json::Map<String, serde_json::Value>,
    pub response: Option<String>,
    pub cookies: Vec<Cookie>,
    pub user_agent: String,
    pub screenshot: Option<String>,
    pub turnstile_token: Option<String>,
}

#[derive(Debug, Clone)]
pub struct ChallengeOutcome {
    pub status: String,
    pub message: String,
    pub result: ChallengeSolution,
}
