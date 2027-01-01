//! URL-only proxies use `--proxy-server`. Authenticated HTTP uses a generated
//! extension with JSON-encoded scheme/host/port/username/password.

use std::fs;
use std::path::Path;

use crate::error::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyConfig {
    pub url: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProxyExtensionFiles {
    pub manifest_json: String,
    pub background_js: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyLaunch {
    ServerArg(String),
    Extension(ProxyExtensionFiles),
}

impl ProxyConfig {
    pub fn authenticated(&self) -> bool {
        self.username.is_some() && self.password.is_some()
    }
}

pub fn proxy_launch(proxy: &ProxyConfig) -> ProxyLaunch {
    if proxy.authenticated() {
        ProxyLaunch::Extension(proxy_extension_files(proxy))
    } else {
        ProxyLaunch::ServerArg(proxy.url.clone())
    }
}

pub fn proxy_extension_files(proxy: &ProxyConfig) -> ProxyExtensionFiles {
    let parsed = url::Url::parse(&proxy.url).ok();
    let scheme = parsed.as_ref().map(|u| u.scheme().to_string());
    let host = parsed
        .as_ref()
        .and_then(|u| u.host_str().map(|s| s.to_string()));
    let port = parsed.as_ref().and_then(proxy_port);
    let username = proxy.username.clone();
    let password = proxy.password.clone();

    let scheme_js = serde_json::to_string(&scheme).unwrap_or_else(|_| "null".into());
    let host_js = serde_json::to_string(&host).unwrap_or_else(|_| "null".into());
    let port_js = serde_json::to_string(&port).unwrap_or_else(|_| "null".into());
    let username_js = serde_json::to_string(&username).unwrap_or_else(|_| "null".into());
    let password_js = serde_json::to_string(&password).unwrap_or_else(|_| "null".into());

    let manifest_json = r#"{
        "version": "1.0.0",
        "manifest_version": 3,
        "name": "Chrome Proxy",
        "permissions": [
            "proxy",
            "tabs",
            "storage",
            "webRequest",
            "webRequestAuthProvider"
        ],
        "host_permissions": [
          "<all_urls>"
        ],
        "background": {
          "service_worker": "background.js"
        },
        "minimum_chrome_version": "76.0.0"
    }
"#
    .to_string();

    let background_js = format!(
        r#"var config = {{
    mode: "fixed_servers",
    rules: {{
      singleProxy: {{
        scheme: {scheme_js},
        host: {host_js},
        port: {port_js}
      }},
      bypassList: ["localhost"]
    }}
  }};

  chrome.proxy.settings.set({{value: config, scope: "regular"}}, function() {{}});

  function callbackFn(details) {{
      return {{
          authCredentials: {{
              username: {username_js},
              password: {password_js}
          }}
      }};
  }}

  chrome.webRequest.onAuthRequired.addListener(
              callbackFn,
              {{urls: ["<all_urls>"]}},
              ['blocking']
);"#
    );

    ProxyExtensionFiles {
        manifest_json,
        background_js,
    }
}

/// Chrome's proxy API needs a number. The `url` crate hides default ports from
/// `port()` (`http://host:80` -> None). Use 80/443 for http/https.
pub fn proxy_port(parsed: &url::Url) -> Option<u16> {
    if let Some(p) = parsed.port() {
        return Some(p);
    }
    match parsed.scheme() {
        "http" => Some(80),
        "https" => Some(443),
        "socks" | "socks4" | "socks5" | "socks5h" => Some(1080),
        _ => parsed.port_or_known_default(),
    }
}

impl ProxyExtensionFiles {
    pub fn write_to(&self, dir: &Path) -> Result<()> {
        fs::create_dir_all(dir)?;
        fs::write(dir.join("manifest.json"), &self.manifest_json)?;
        fs::write(dir.join("background.js"), &self.background_js)?;
        Ok(())
    }
}
