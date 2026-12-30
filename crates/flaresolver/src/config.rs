//! Env names match `src/flaresolverr.py`, `src/utils.py`, and README.
//! `HOST` defaults to 127.0.0.1 (this rewrite; Python used 0.0.0.0).

use std::collections::HashMap;
use std::io::Write;

#[derive(Debug, Clone)]
pub struct Config {
    pub log_level: String,
    pub log_file: Option<String>,
    pub log_html: bool,
    pub headless: bool,
    pub disable_media: bool,
    pub browser_wait_timeout: i64,
    pub test_url: String,
    pub host: String,
    pub port: u16,
    pub prometheus_enabled: bool,
    pub prometheus_port: u16,
    pub proxy_url: Option<String>,
    pub proxy_username: Option<String>,
    pub proxy_password: Option<String>,
    pub captcha_solver: Option<String>,
    pub tz: String,
    pub lang: Option<String>,
    pub chrome_path: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self::from_map(&HashMap::new()).expect("defaults")
    }
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        Self::from_map(&std::env::vars().collect())
    }

    pub fn from_map(map: &HashMap<String, String>) -> Result<Self, String> {
        Ok(Self {
            log_level: env_or(map, "LOG_LEVEL", "info").to_ascii_uppercase(),
            log_file: nonempty(map, "LOG_FILE"),
            log_html: env_bool(map, "LOG_HTML", false),
            headless: env_bool(map, "HEADLESS", true),
            disable_media: env_bool(map, "DISABLE_MEDIA", false),
            browser_wait_timeout: env_i64(map, "BROWSER_WAIT_TIMEOUT", 1)?,
            test_url: env_or(map, "TEST_URL", "https://www.google.com"),
            host: env_or(map, "HOST", "127.0.0.1"),
            port: env_u16(map, "PORT", 8191)?,
            prometheus_enabled: env_bool(map, "PROMETHEUS_ENABLED", false),
            prometheus_port: env_u16(map, "PROMETHEUS_PORT", 8192)?,
            proxy_url: nonempty(map, "PROXY_URL"),
            proxy_username: nonempty(map, "PROXY_USERNAME"),
            proxy_password: nonempty(map, "PROXY_PASSWORD"),
            captcha_solver: nonempty(map, "CAPTCHA_SOLVER"),
            tz: env_or(map, "TZ", "UTC"),
            lang: nonempty(map, "LANG"),
            chrome_path: nonempty(map, "CHROME_PATH"),
        })
    }

    pub fn captcha_solver_is_unused(&self) -> bool {
        match self.captcha_solver.as_deref() {
            None => false,
            Some(s) if s.eq_ignore_ascii_case("none") => false,
            Some(_) => true,
        }
    }

    pub fn listen_addr(&self) -> Result<std::net::SocketAddr, String> {
        socket_addr(&self.host, self.port)
    }

    pub fn prometheus_addr(&self) -> Result<std::net::SocketAddr, String> {
        socket_addr(&self.host, self.prometheus_port)
    }
}

pub fn socket_addr(host: &str, port: u16) -> Result<std::net::SocketAddr, String> {
    let spec = if host.contains(':') && !host.starts_with('[') {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    };
    spec.parse()
        .map_err(|e| format!("invalid bind address {spec}: {e}"))
}

fn env_or(map: &HashMap<String, String>, key: &str, default: &str) -> String {
    map.get(key)
        .map(|s| s.as_str())
        .filter(|s| !s.is_empty())
        .unwrap_or(default)
        .to_string()
}

fn nonempty(map: &HashMap<String, String>, key: &str) -> Option<String> {
    map.get(key)
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
}

fn env_bool(map: &HashMap<String, String>, key: &str, default: bool) -> bool {
    match map.get(key) {
        Some(v) => v.eq_ignore_ascii_case("true"),
        None => default,
    }
}

fn env_u16(map: &HashMap<String, String>, key: &str, default: u16) -> Result<u16, String> {
    match map.get(key) {
        None => Ok(default),
        Some(v) => v
            .parse()
            .map_err(|_| format!("invalid {key}={v}, expected integer")),
    }
}

fn env_i64(map: &HashMap<String, String>, key: &str, default: i64) -> Result<i64, String> {
    match map.get(key) {
        None => Ok(default),
        Some(v) => v
            .parse()
            .map_err(|_| format!("invalid {key}={v}, expected integer")),
    }
}

pub fn init_tracing(config: &Config) {
    use tracing_subscriber::prelude::*;

    let level = match config.log_level.to_ascii_uppercase().as_str() {
        "DEBUG" => tracing::Level::DEBUG,
        "WARNING" | "WARN" => tracing::Level::WARN,
        "ERROR" | "CRITICAL" => tracing::Level::ERROR,
        _ => tracing::Level::INFO,
    };
    let filter = tracing_subscriber::filter::LevelFilter::from_level(level);
    let stdout_layer = tracing_subscriber::fmt::layer()
        .with_target(false)
        .with_ansi(false)
        .with_thread_ids(config.log_level.eq_ignore_ascii_case("debug"));

    if let Some(path) = &config.log_file {
        let p = std::path::Path::new(path);
        if let Some(parent) = p.parent() {
            if !parent.as_os_str().is_empty() {
                let _ = std::fs::create_dir_all(parent);
            }
        }
        match std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(p)
        {
            Ok(file) => {
                let file_layer = tracing_subscriber::fmt::layer()
                    .with_ansi(false)
                    .with_target(false)
                    .with_writer(std::sync::Mutex::new(IoWrite(file)));
                tracing_subscriber::registry()
                    .with(filter)
                    .with(stdout_layer)
                    .with(file_layer)
                    .init();
                return;
            }
            Err(e) => {
                let _ = writeln!(std::io::stderr(), "LOG_FILE={path} open failed: {e}");
            }
        }
    }

    tracing_subscriber::registry()
        .with(filter)
        .with(stdout_layer)
        .init();
}

struct IoWrite<T>(T);

impl<T: std::io::Write> std::io::Write for IoWrite<T> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        self.0.write(buf)
    }
    fn flush(&mut self) -> std::io::Result<()> {
        self.0.flush()
    }
}
