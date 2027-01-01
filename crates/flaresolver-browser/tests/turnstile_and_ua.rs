//! Turnstile is Tab then Space. CAPTCHA_SOLVER is not implemented. UA Headless strip. Window size.

use flaresolver_browser::{
    captcha_solver_is_implemented, chromium_args, strip_headless_from_ua, turnstile_key_sequence,
    CdpKey, LaunchOptions, FOCUS_HELPER_JS, TURNSTILE_VALUE_JS, WEBDRIVER_STEALTH_SCRIPT,
    WINDOW_SIZE,
};

#[test]
fn tabs_till_verify_is_tab_then_space() {
    assert_eq!(turnstile_key_sequence(1), vec![CdpKey::Tab, CdpKey::Space]);
    assert_eq!(
        turnstile_key_sequence(3),
        vec![CdpKey::Tab, CdpKey::Tab, CdpKey::Tab, CdpKey::Space]
    );
    assert_eq!(turnstile_key_sequence(0), vec![CdpKey::Space]);
}

#[test]
fn captcha_solver_is_not_implemented() {
    let prev = std::env::var_os("CAPTCHA_SOLVER");
    std::env::set_var("CAPTCHA_SOLVER", "hcaptcha");
    assert!(
        !captcha_solver_is_implemented(),
        "CAPTCHA_SOLVER must remain a no-op in this crate"
    );
    match prev {
        Some(v) => std::env::set_var("CAPTCHA_SOLVER", v),
        None => std::env::remove_var("CAPTCHA_SOLVER"),
    }
}

#[test]
fn stealth_script_hides_navigator_webdriver() {
    assert!(WEBDRIVER_STEALTH_SCRIPT.contains("navigator"));
    assert!(WEBDRIVER_STEALTH_SCRIPT.contains("webdriver"));
    assert!(WEBDRIVER_STEALTH_SCRIPT.contains("undefined"));
}

#[test]
fn strip_headless_matches_python_re_sub() {
    assert_eq!(
        strip_headless_from_ua("Mozilla/5.0 HeadlessChrome/120.0.0.0"),
        "Mozilla/5.0 Chrome/120.0.0.0"
    );
    assert_eq!(strip_headless_from_ua("HEADLESS"), "");
    assert_eq!(strip_headless_from_ua("headless"), "");
    assert_eq!(
        strip_headless_from_ua("Mozilla/5.0 Chrome/120.0.0.0"),
        "Mozilla/5.0 Chrome/120.0.0.0"
    );
}

#[test]
fn turnstile_value_js_reads_live_dom_property() {
    assert!(TURNSTILE_VALUE_JS.contains("querySelector"));
    assert!(TURNSTILE_VALUE_JS.contains("cf-turnstile-response"));
    assert!(TURNSTILE_VALUE_JS.contains(".value"));
}

#[test]
fn focus_helper_js_matches_python_between_attempts() {
    assert!(FOCUS_HELPER_JS.contains("__focus_helper"));
    assert!(FOCUS_HELPER_JS.contains("el.style.top = '0'"));
    assert!(FOCUS_HELPER_JS.contains("el.style.left = '0'"));
    assert!(FOCUS_HELPER_JS.contains("el.style.opacity = '0.01'"));
    assert!(FOCUS_HELPER_JS.contains("el.focus()"));
}

#[test]
fn window_size_1920x1080() {
    assert_eq!(WINDOW_SIZE, (1920, 1080));
    let args = chromium_args(&LaunchOptions::default());
    assert!(args.iter().any(|a| a == "--window-size=1920,1080"));
}
