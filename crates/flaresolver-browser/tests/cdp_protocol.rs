use flaresolver_browser::{CDP_METHODS, MEDIA_BLOCK_URLS};

#[test]
fn trimmed_protocol_covers_required_domains() {
    for method in [
        "Browser.close",
        "Target.attachToTarget",
        "Page.navigate",
        "Page.addScriptToEvaluateOnNewDocument",
        "Page.captureScreenshot",
        "Runtime.evaluate",
        "Network.setBlockedURLs",
        "Network.getAllCookies",
        "Input.dispatchKeyEvent",
        "DOM.getDocument",
        "Emulation.setUserAgentOverride",
    ] {
        assert!(CDP_METHODS.contains(&method), "missing {method}");
    }
    assert!(!CDP_METHODS.iter().any(|m| m.contains("Selenium")));
}

#[test]
fn media_block_list_matches_python() {
    assert!(MEDIA_BLOCK_URLS.contains(&"*.png"));
    assert!(MEDIA_BLOCK_URLS.contains(&"*.css"));
    assert!(MEDIA_BLOCK_URLS.contains(&"*.woff2"));
    assert!(MEDIA_BLOCK_URLS.contains(&"*.PNG"));
    assert!(MEDIA_BLOCK_URLS.contains(&"*.CSS"));
}
