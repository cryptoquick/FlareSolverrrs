//! Hermetic challenge detector tests. No Chromium.

use std::fs;
use std::path::PathBuf;

use flaresolver_browser::{
    classify_html, document_title, html_has_selector, html_has_turnstile, AccessDeniedMatch,
    ChallengeMatch, PageClass, ACCESS_DENIED_SELECTORS, ACCESS_DENIED_TITLES, CHALLENGE_SELECTORS,
    CHALLENGE_TITLES, TURNSTILE_SELECTORS,
};

fn html_samples_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../html_samples")
}

fn read_sample(name: &str) -> String {
    let path = html_samples_dir().join(name);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

fn access_denied_fixture() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/access_denied.html");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
}

const SAMPLES: &[&str] = &[
    "cloudflare_init_v1.html",
    "cloudflare_spinner_v1.html",
    "cloudflare_captcha_hcaptcha_v1.html",
    "cloudflare_captcha_norobot_v1.html",
];

#[test]
fn python_title_and_selector_constants() {
    assert_eq!(
        ACCESS_DENIED_TITLES,
        ["Access denied", "Attention Required! | Cloudflare"]
    );
    assert_eq!(
        ACCESS_DENIED_SELECTORS,
        [
            "div.cf-error-title span.cf-code-label span",
            "#cf-error-details div.cf-error-overview h1"
        ]
    );
    assert_eq!(CHALLENGE_TITLES, ["Just a moment...", "DDoS-Guard"]);
    assert_eq!(
        CHALLENGE_SELECTORS,
        [
            "#cf-challenge-running",
            ".ray_id",
            ".attack-box",
            "#cf-please-wait",
            "#challenge-spinner",
            "#trk_jschal_js",
            "#turnstile-wrapper",
            ".lds-ring",
            "td.info #js_info",
            "div.vc div.text-box h2",
        ]
    );
    assert_eq!(TURNSTILE_SELECTORS, ["input[name='cf-turnstile-response']"]);
}

#[test]
fn four_html_samples_are_challenges() {
    for name in SAMPLES {
        let html = read_sample(name);
        let title = document_title(&html);
        assert_eq!(title, "Just a moment...", "{name} title");
        assert!(
            html_has_selector(&html, "#cf-challenge-running"),
            "{name} missing #cf-challenge-running"
        );
        match classify_html(&html) {
            PageClass::Challenge {
                via: ChallengeMatch::Title(t),
            } => assert_eq!(t, "Just a moment..."),
            other => panic!("{name} classified as {other:?}, expected challenge via title"),
        }
        assert!(
            !html_has_turnstile(&html),
            "{name} should not have turnstile input"
        );
    }
}

#[test]
fn spinner_hcaptcha_norobot_have_lds_ring() {
    for name in [
        "cloudflare_spinner_v1.html",
        "cloudflare_captcha_hcaptcha_v1.html",
        "cloudflare_captcha_norobot_v1.html",
    ] {
        let html = read_sample(name);
        assert!(html_has_selector(&html, ".lds-ring"), "{name}");
        assert!(html_has_selector(&html, "#cf-challenge-spinner"), "{name}");
        assert!(
            !html_has_selector(&html, "#challenge-spinner"),
            "{name} uses cf-challenge-spinner, not #challenge-spinner"
        );
    }
}

#[test]
fn init_sample_has_running_not_lds_ring() {
    let html = read_sample("cloudflare_init_v1.html");
    assert!(html_has_selector(&html, "#cf-challenge-running"));
    assert!(!html_has_selector(&html, ".lds-ring"));
}

#[test]
fn access_denied_fixture_matches_python_titles_and_selectors() {
    let html = access_denied_fixture();
    let title = document_title(&html);
    assert!(
        title.starts_with("Access denied"),
        "title must start with Access denied, got {title:?}"
    );
    for selector in ACCESS_DENIED_SELECTORS {
        assert!(html_has_selector(&html, selector), "missing {selector}");
    }
    assert!(html.contains("Attention Required! | Cloudflare"));
    match classify_html(&html) {
        PageClass::AccessDenied {
            via: AccessDeniedMatch::Title(t),
        } => assert!(t.starts_with("Access denied") || t == "Attention Required! | Cloudflare"),
        other => panic!("expected access denied, got {other:?}"),
    }
}

#[test]
fn ddos_guard_title_is_challenge() {
    let html = "<html><head><title>DDoS-Guard</title></head><body></body></html>";
    match classify_html(html) {
        PageClass::Challenge {
            via: ChallengeMatch::Title(t),
        } => assert_eq!(t, "DDoS-Guard"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn challenge_title_is_case_insensitive_exact() {
    let html = "<html><head><title>just a moment...</title></head><body></body></html>";
    match classify_html(html) {
        PageClass::Challenge {
            via: ChallengeMatch::Title(_),
        } => {}
        other => panic!("{other:?}"),
    }
    let almost = "<html><head><title>Just a moment... please</title></head><body></body></html>";
    assert!(
        matches!(classify_html(almost), PageClass::Clean),
        "Python uses exact title_is, not prefix, for challenge titles"
    );
}

#[test]
fn access_denied_title_is_prefix() {
    let html = "<html><head><title>Access denied - Foo</title></head><body></body></html>";
    match classify_html(html) {
        PageClass::AccessDenied {
            via: AccessDeniedMatch::Title(t),
        } => assert!(t.starts_with("Access denied")),
        other => panic!("{other:?}"),
    }
}

#[test]
fn attention_required_title_is_access_denied() {
    let html =
        "<html><head><title>Attention Required! | Cloudflare</title></head><body></body></html>";
    match classify_html(html) {
        PageClass::AccessDenied {
            via: AccessDeniedMatch::Title(t),
        } => assert_eq!(t, "Attention Required! | Cloudflare"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn access_denied_selector_without_title() {
    let html = r#"<html><head><title>Example</title></head><body>
        <div class="cf-error-title"><span class="cf-code-label"><span>1020</span></span></div>
        </body></html>"#;
    match classify_html(html) {
        PageClass::AccessDenied {
            via: AccessDeniedMatch::Selector(s),
        } => assert_eq!(s, ACCESS_DENIED_SELECTORS[0]),
        other => panic!("{other:?}"),
    }
}

#[test]
fn challenge_selector_without_title() {
    let html = r#"<html><head><title>Example</title></head><body>
        <div class="ray_id">ray</div>
        </body></html>"#;
    match classify_html(html) {
        PageClass::Challenge {
            via: ChallengeMatch::Selector(s),
        } => assert_eq!(s, ".ray_id"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn custom_challenge_selectors() {
    let ebook = r#"<html><head><title>x</title></head><body>
        <table><tr><td class="info"><span id="js_info">wait</span></td></tr></table>
        </body></html>"#;
    assert!(html_has_selector(ebook, "td.info #js_info"));
    match classify_html(ebook) {
        PageClass::Challenge {
            via: ChallengeMatch::Selector(s),
        } => assert_eq!(s, "td.info #js_info"),
        other => panic!("{other:?}"),
    }

    let fairlane = r#"<html><head><title>x</title></head><body>
        <div class="vc"><div class="text-box"><h2>Just a moment</h2></div></div>
        </body></html>"#;
    assert!(html_has_selector(fairlane, "div.vc div.text-box h2"));
    match classify_html(fairlane) {
        PageClass::Challenge {
            via: ChallengeMatch::Selector(s),
        } => assert_eq!(s, "div.vc div.text-box h2"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn turnstile_selector() {
    let html = r#"<html><head><title>Just a moment...</title></head><body>
        <input type="hidden" name="cf-turnstile-response" value="">
        </body></html>"#;
    assert!(html_has_turnstile(html));
    assert!(html_has_selector(html, TURNSTILE_SELECTORS[0]));
}

#[test]
fn clean_html_is_not_challenge() {
    let html =
        "<html><head><title>Example Domain</title></head><body><h1>Example</h1></body></html>";
    assert!(matches!(classify_html(html), PageClass::Clean));
}

#[test]
fn access_denied_takes_priority_over_challenge() {
    let html = r#"<html><head><title>Access denied</title></head><body>
        <div id="cf-challenge-running"></div>
        </body></html>"#;
    assert!(matches!(
        classify_html(html),
        PageClass::AccessDenied { .. }
    ));
}
