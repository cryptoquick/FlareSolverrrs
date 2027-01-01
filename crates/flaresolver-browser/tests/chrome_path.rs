//! Chrome binary search order: CHROME_PATH, then chromium, chromium-browser, google-chrome.

use std::path::{Path, PathBuf};

use flaresolver_browser::{
    resolve_chrome_path, test_url_from_env, CHROME_SEARCH_NAMES, DEFAULT_TEST_URL,
};

#[test]
fn search_names_order() {
    assert_eq!(
        CHROME_SEARCH_NAMES,
        ["chromium", "chromium-browser", "google-chrome"]
    );
}

#[test]
fn chrome_path_env_wins() {
    let found = resolve_chrome_path(
        Some("/opt/custom/chrome"),
        [PathBuf::from("/usr/bin")],
        |p| p == Path::new("/opt/custom/chrome"),
    );
    assert_eq!(found.as_deref(), Some(Path::new("/opt/custom/chrome")));
}

#[test]
fn chrome_path_env_falls_through_when_missing() {
    let found = resolve_chrome_path(
        Some("/opt/missing/chrome"),
        [PathBuf::from("/usr/bin")],
        |p| p == Path::new("/usr/bin/chromium"),
    );
    assert_eq!(found.as_deref(), Some(Path::new("/usr/bin/chromium")));
}

#[test]
fn name_order_beats_later_names_in_same_dir() {
    let found = resolve_chrome_path(None, [PathBuf::from("/usr/bin")], |p| {
        p == Path::new("/usr/bin/chromium")
            || p == Path::new("/usr/bin/google-chrome")
            || p == Path::new("/usr/bin/chromium-browser")
    });
    assert_eq!(found.as_deref(), Some(Path::new("/usr/bin/chromium")));
}

#[test]
fn chromium_in_later_path_beats_google_chrome_in_earlier_path() {
    let found = resolve_chrome_path(
        None,
        [PathBuf::from("/opt/bin"), PathBuf::from("/usr/bin")],
        |p| p == Path::new("/opt/bin/google-chrome") || p == Path::new("/usr/bin/chromium"),
    );
    assert_eq!(found.as_deref(), Some(Path::new("/usr/bin/chromium")));
}

#[test]
fn chromium_browser_when_chromium_absent() {
    let found = resolve_chrome_path(None, [PathBuf::from("/usr/bin")], |p| {
        p == Path::new("/usr/bin/chromium-browser")
    });
    assert_eq!(
        found.as_deref(),
        Some(Path::new("/usr/bin/chromium-browser"))
    );
}

#[test]
fn missing_returns_none() {
    let found = resolve_chrome_path(None, [PathBuf::from("/usr/bin")], |_| false);
    assert!(found.is_none());
}

#[test]
fn default_test_url_is_google() {
    assert_eq!(DEFAULT_TEST_URL, "https://www.google.com");
}

#[test]
fn test_url_env_override() {
    let prev = std::env::var_os("TEST_URL");
    std::env::set_var("TEST_URL", "http://127.0.0.1:9/health");
    assert_eq!(test_url_from_env(), "http://127.0.0.1:9/health");
    match prev {
        Some(v) => std::env::set_var("TEST_URL", v),
        None => std::env::remove_var("TEST_URL"),
    }
}
