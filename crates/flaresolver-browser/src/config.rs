pub fn env_truthy(raw: &str) -> bool {
    raw.eq_ignore_ascii_case("true")
}

pub fn env_flag(name: &str, default: bool) -> bool {
    match std::env::var(name) {
        Ok(v) => env_truthy(&v),
        Err(_) => default,
    }
}

pub fn env_headless() -> bool {
    env_flag("HEADLESS", true)
}

pub fn env_disable_media() -> bool {
    env_flag("DISABLE_MEDIA", false)
}

pub fn env_chrome_no_sandbox() -> bool {
    env_flag("CHROME_NO_SANDBOX", false)
}

pub fn env_browser_wait_timeout_secs() -> u64 {
    std::env::var("BROWSER_WAIT_TIMEOUT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1)
}

pub const DEFAULT_TEST_URL: &str = "https://www.google.com";

pub fn test_url_from_env() -> String {
    std::env::var("TEST_URL").unwrap_or_else(|_| DEFAULT_TEST_URL.to_string())
}

pub fn should_start_xvfb(headless: bool, windows: bool) -> bool {
    headless && !windows
}
