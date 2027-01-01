//! Env names from `src/flaresolverr.py`, `src/utils.py`, and README.

use flaresolver::Config;
use std::collections::HashMap;

fn cfg(pairs: &[(&str, &str)]) -> Config {
    let map = pairs
        .iter()
        .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
        .collect::<HashMap<_, _>>();
    Config::from_map(&map).expect("config")
}

#[test]
fn host_defaults_to_loopback_not_unspecified() {
    let c = Config::from_map(&HashMap::new()).unwrap();
    assert_eq!(c.host, "127.0.0.1");
    assert_eq!(c.port, 8191);
}

#[test]
fn host_env_overrides_default() {
    let c = cfg(&[("HOST", "0.0.0.0")]);
    assert_eq!(c.host, "0.0.0.0");
}

#[test]
fn python_env_names_and_defaults() {
    let c = Config::from_map(&HashMap::new()).unwrap();
    assert_eq!(c.log_level, "INFO");
    assert!(c.log_file.is_none());
    assert!(!c.log_html);
    assert!(c.headless);
    assert!(!c.disable_media);
    assert_eq!(c.browser_wait_timeout, 1);
    assert_eq!(c.test_url, "https://www.google.com");
    assert!(!c.prometheus_enabled);
    assert_eq!(c.prometheus_port, 8192);
    assert!(c.proxy_url.is_none());
    assert!(c.proxy_username.is_none());
    assert!(c.proxy_password.is_none());
    assert!(c.captcha_solver.is_none());
    assert_eq!(c.tz, "UTC");
    assert!(c.lang.is_none());
    assert!(c.chrome_path.is_none());
}

#[test]
fn python_env_names_are_read() {
    let c = cfg(&[
        ("LOG_LEVEL", "debug"),
        ("LOG_FILE", "/tmp/flaresolverr.log"),
        ("LOG_HTML", "true"),
        ("HEADLESS", "false"),
        ("DISABLE_MEDIA", "true"),
        ("BROWSER_WAIT_TIMEOUT", "5"),
        ("TEST_URL", "https://example.com"),
        ("PORT", "9000"),
        ("HOST", "127.0.0.1"),
        ("PROMETHEUS_ENABLED", "true"),
        ("PROMETHEUS_PORT", "9192"),
        ("PROXY_URL", "http://127.0.0.1:8080"),
        ("PROXY_USERNAME", "testuser"),
        ("PROXY_PASSWORD", "testpass"),
        ("CAPTCHA_SOLVER", "hcaptcha"),
        ("TZ", "Europe/London"),
        ("LANG", "en_US"),
        ("CHROME_PATH", "/usr/bin/chromium"),
    ]);
    assert_eq!(c.log_level, "DEBUG");
    assert_eq!(c.log_file.as_deref(), Some("/tmp/flaresolverr.log"));
    assert!(c.log_html);
    assert!(!c.headless);
    assert!(c.disable_media);
    assert_eq!(c.browser_wait_timeout, 5);
    assert_eq!(c.test_url, "https://example.com");
    assert_eq!(c.port, 9000);
    assert!(c.prometheus_enabled);
    assert_eq!(c.prometheus_port, 9192);
    assert_eq!(c.proxy_url.as_deref(), Some("http://127.0.0.1:8080"));
    assert_eq!(c.proxy_username.as_deref(), Some("testuser"));
    assert_eq!(c.proxy_password.as_deref(), Some("testpass"));
    assert_eq!(c.captcha_solver.as_deref(), Some("hcaptcha"));
    assert_eq!(c.tz, "Europe/London");
    assert_eq!(c.lang.as_deref(), Some("en_US"));
    assert_eq!(c.chrome_path.as_deref(), Some("/usr/bin/chromium"));
}

#[test]
fn bool_env_only_true_is_true_like_python() {
    let c = cfg(&[
        ("HEADLESS", "yes"),
        ("LOG_HTML", "1"),
        ("PROMETHEUS_ENABLED", "True"),
    ]);
    assert!(!c.headless);
    assert!(!c.log_html);
    assert!(c.prometheus_enabled);
}

#[test]
fn captcha_solver_is_unused_when_set() {
    let c = cfg(&[("CAPTCHA_SOLVER", "hcaptcha")]);
    assert!(c.captcha_solver_is_unused());
    let c = cfg(&[("CAPTCHA_SOLVER", "none")]);
    assert!(!c.captcha_solver_is_unused());
}
