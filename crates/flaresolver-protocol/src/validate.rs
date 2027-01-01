//! URL scheme allowlist and PROXY_* env merge from `src/flaresolverr.py`.

use serde_json::{json, Value};

use crate::messages::ERR_URL_SCHEME;

pub fn url_scheme(url: &str) -> &str {
    match url.split_once(':') {
        Some((scheme, _)) => scheme,
        None => "",
    }
}

pub fn url_scheme_allowed(url: &str) -> bool {
    let scheme = url_scheme(url).to_ascii_lowercase();
    scheme == "http" || scheme == "https"
}

pub fn check_url_scheme(url: &str) -> Result<(), String> {
    if url_scheme_allowed(url) {
        Ok(())
    } else {
        Err(ERR_URL_SCHEME.to_string())
    }
}

/// Hostname for Prometheus `domain` label. Python: `urllib.parse.urlparse(url).hostname`.
pub fn hostname_from_url(url: &str) -> Option<String> {
    let rest = url.split_once("://").map(|(_, r)| r).unwrap_or(url);
    let hostport = rest.split('/').next().unwrap_or("");
    let hostport = hostport.split('?').next().unwrap_or("");
    let after_auth = hostport.rsplit('@').next().unwrap_or(hostport);
    if after_auth.starts_with('[') {
        let end = after_auth.find(']')?;
        let host = &after_auth[1..end];
        if host.is_empty() {
            None
        } else {
            Some(host.to_string())
        }
    } else {
        let host = after_auth.split(':').next().unwrap_or("");
        if host.is_empty() {
            None
        } else {
            Some(host.to_string())
        }
    }
}

/// Python: `'proxy' not in data or not data.get('proxy')`.
/// An empty object `{}` is truthy and counts as present.
pub fn body_has_proxy(value: &Value) -> bool {
    match value.get("proxy") {
        None | Some(Value::Null) => false,
        Some(Value::Bool(false)) => false,
        Some(Value::Number(n)) if n.as_f64() == Some(0.0) => false,
        Some(Value::String(s)) if s.is_empty() => false,
        Some(Value::Array(a)) if a.is_empty() => false,
        Some(_) => true,
    }
}

pub fn merge_env_proxy(
    body: &mut Value,
    proxy_url: Option<&str>,
    proxy_username: Option<&str>,
    proxy_password: Option<&str>,
) {
    if body_has_proxy(body) {
        return;
    }
    let Some(url) = proxy_url.filter(|s| !s.is_empty()) else {
        return;
    };
    if proxy_username.is_none() && proxy_password.is_none() {
        body["proxy"] = json!({ "url": url });
    } else {
        body["proxy"] = json!({
            "url": url,
            "username": proxy_username,
            "password": proxy_password,
        });
    }
}
