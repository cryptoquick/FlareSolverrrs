//! Serde DTOs. JSON keys match `src/dtos.py` (`object_to_dict` uses instance `__dict__`).

use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::messages::{
    DEFAULT_MAX_TIMEOUT_MS, ERR_GET_POST_BODY, ERR_GET_URL_MANDATORY, ERR_POST_DATA_MANDATORY,
};

fn deserialize_intish<'de, D>(deserializer: D) -> Result<Option<i64>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<Value>::deserialize(deserializer)?;
    Ok(match value {
        None | Some(Value::Null) => None,
        Some(Value::Number(n)) => n.as_f64().map(|f| f.trunc() as i64),
        Some(Value::String(s)) => s.parse::<f64>().ok().map(|f| f.trunc() as i64),
        Some(_) => None,
    })
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct Proxy {
    pub url: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub username: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Cookie {
    pub name: String,
    pub value: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expiry: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<i64>,
    #[serde(rename = "httpOnly", default, skip_serializing_if = "Option::is_none")]
    pub http_only: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub secure: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<bool>,
    #[serde(rename = "sameSite", default, skip_serializing_if = "Option::is_none")]
    pub same_site: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct V1Request {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cookies: Option<Vec<Cookie>>,
    #[serde(
        default,
        deserialize_with = "deserialize_intish",
        skip_serializing_if = "Option::is_none"
    )]
    pub max_timeout: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proxy: Option<Proxy>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(
        rename = "session_ttl_minutes",
        default,
        deserialize_with = "deserialize_intish",
        skip_serializing_if = "Option::is_none"
    )]
    pub session_ttl_minutes: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub post_data: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_only_cookies: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_screenshot: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub download: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub return_raw_html: Option<bool>,
    #[serde(
        default,
        deserialize_with = "deserialize_intish",
        skip_serializing_if = "Option::is_none"
    )]
    pub wait_in_seconds: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disable_media: Option<bool>,
    #[serde(
        rename = "tabs_till_verify",
        default,
        deserialize_with = "deserialize_intish",
        skip_serializing_if = "Option::is_none"
    )]
    pub tabs_till_verify: Option<i64>,
}

impl V1Request {
    pub fn effective_max_timeout_ms(&self) -> u64 {
        match self.max_timeout {
            Some(v) if v >= 1 => v as u64,
            _ => DEFAULT_MAX_TIMEOUT_MS,
        }
    }

    pub fn normalize_max_timeout(&mut self) {
        if self.max_timeout.map(|v| v < 1).unwrap_or(true) {
            self.max_timeout = Some(DEFAULT_MAX_TIMEOUT_MS as i64);
        }
    }

    pub fn session_id(&self) -> Option<&str> {
        self.session
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn return_only_cookies(&self) -> bool {
        self.return_only_cookies == Some(true)
    }

    pub fn return_screenshot(&self) -> bool {
        self.return_screenshot == Some(true)
    }

    pub fn validate_get(&self) -> Result<(), String> {
        if self.url.is_none() {
            return Err(ERR_GET_URL_MANDATORY.to_string());
        }
        if self.post_data.is_some() {
            return Err(ERR_GET_POST_BODY.to_string());
        }
        Ok(())
    }

    pub fn validate_post(&self) -> Result<(), String> {
        if self.post_data.is_none() {
            return Err(ERR_POST_DATA_MANDATORY.to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ChallengeResolutionResult {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub response: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cookies: Option<Vec<Cookie>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user_agent: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub screenshot: Option<String>,
    #[serde(
        rename = "turnstile_token",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub turnstile_token: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct ChallengeResolution {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result: Option<ChallengeResolutionResult>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct V1Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sessions: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub start_timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_timestamp: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solution: Option<ChallengeResolutionResult>,
    /// Maps Python `__error_500__`. Never serialized (`object_to_dict` strips `__*`).
    #[serde(skip)]
    pub error_500: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct IndexResponse {
    pub msg: String,
    pub version: String,
    pub user_agent: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HealthResponse {
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct HttpErrorBody {
    pub error: String,
    pub status_code: u16,
}

impl HttpErrorBody {
    pub fn not_found(path: &str) -> Self {
        Self {
            error: format!("Not found: '{path}'"),
            status_code: 404,
        }
    }
}
