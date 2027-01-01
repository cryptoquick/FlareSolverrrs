//! Port of ACCESS_DENIED_*, CHALLENGE_*, TURNSTILE_SELECTORS and the
//! title/selector checks inside `_evil_logic`.

pub use crate::html::{document_title, html_has_selector};

pub const ACCESS_DENIED_TITLES: &[&str] = &["Access denied", "Attention Required! | Cloudflare"];

pub const ACCESS_DENIED_SELECTORS: &[&str] = &[
    "div.cf-error-title span.cf-code-label span",
    "#cf-error-details div.cf-error-overview h1",
];

pub const CHALLENGE_TITLES: &[&str] = &["Just a moment...", "DDoS-Guard"];

pub const CHALLENGE_SELECTORS: &[&str] = &[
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
];

pub const TURNSTILE_SELECTORS: &[&str] = &["input[name='cf-turnstile-response']"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AccessDeniedMatch {
    Title(String),
    Selector(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ChallengeMatch {
    Title(String),
    Selector(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageClass {
    AccessDenied { via: AccessDeniedMatch },
    Challenge { via: ChallengeMatch },
    Clean,
}

pub fn classify_html(html: &str) -> PageClass {
    let title = document_title(html);
    if let Some(via) = access_denied_title(&title) {
        return PageClass::AccessDenied {
            via: AccessDeniedMatch::Title(via),
        };
    }
    if let Some(sel) = ACCESS_DENIED_SELECTORS
        .iter()
        .copied()
        .find(|s| html_has_selector(html, s))
    {
        return PageClass::AccessDenied {
            via: AccessDeniedMatch::Selector(sel.to_string()),
        };
    }
    if let Some(via) = challenge_title(&title) {
        return PageClass::Challenge {
            via: ChallengeMatch::Title(via),
        };
    }
    if let Some(sel) = CHALLENGE_SELECTORS
        .iter()
        .copied()
        .find(|s| html_has_selector(html, s))
    {
        return PageClass::Challenge {
            via: ChallengeMatch::Selector(sel.to_string()),
        };
    }
    PageClass::Clean
}

pub fn access_denied_title(page_title: &str) -> Option<String> {
    ACCESS_DENIED_TITLES
        .iter()
        .find(|t| page_title.starts_with(*t))
        .map(|_| page_title.to_string())
}

pub fn challenge_title(page_title: &str) -> Option<String> {
    CHALLENGE_TITLES.iter().find_map(|t| {
        if t.eq_ignore_ascii_case(page_title) {
            Some((*t).to_string())
        } else {
            None
        }
    })
}

pub fn html_has_turnstile(html: &str) -> bool {
    TURNSTILE_SELECTORS
        .iter()
        .any(|s| html_has_selector(html, s))
}
