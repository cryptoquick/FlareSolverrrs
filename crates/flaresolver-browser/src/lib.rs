//! Chromium CDP client and Cloudflare challenge loop for flaresolver.
//! Compatible with FlareSolverr 3.5.2 JSON challenge behavior.

mod cdp;
mod challenge;
mod chrome;
mod config;
mod detect;
mod error;
mod html;
mod page;
mod post;
mod proxy;
mod sessions;
mod smoke;
mod turnstile;
mod types;
mod ua;

pub use cdp::CDP_METHODS;
pub use challenge::{
    click_verify, evil_logic, set_human_pauses, FOCUS_HELPER_JS, TURNSTILE_VALUE_JS,
};
pub use chrome::{
    abort_failed_launch, args_have_chrome_headless, block_on_in_drop, chromium_args,
    drop_shutdown_run, find_chrome_on_path, is_arm_arch, path_is_executable, remove_profile_dir,
    resolve_chrome_path, spawn_argv, wait_for_x_socket, wait_for_x_socket_while,
    x11_unix_socket_path, xvfb_display_num, LaunchCleanup, LaunchOptions,
    BROWSER_CLOSE_DROP_TIMEOUT, CHROME_SEARCH_NAMES, DROP_SEQUENCE, MEDIA_BLOCK_URLS,
    SANDBOX_FLAGS, XVFB_DISPLAY_BASE, XVFB_DISPLAY_MOD, XVFB_SOCKET_WAIT,
};
pub use config::{
    env_browser_wait_timeout_secs, env_chrome_no_sandbox, env_flag, env_headless, env_truthy,
    should_start_xvfb, test_url_from_env, DEFAULT_TEST_URL,
};
pub use detect::{
    classify_html, document_title, html_has_selector, html_has_turnstile, AccessDeniedMatch,
    ChallengeMatch, PageClass, ACCESS_DENIED_SELECTORS, ACCESS_DENIED_TITLES, CHALLENGE_SELECTORS,
    CHALLENGE_TITLES, TURNSTILE_SELECTORS,
};
pub use error::{Error, ErrorKind, Result};
pub use page::{Chromium, PageSession};
pub use post::{build_post_data_url, build_post_form, build_post_html};
pub use proxy::{proxy_launch, proxy_port, ProxyConfig, ProxyExtensionFiles, ProxyLaunch};
pub use sessions::{BrowserHandle, RecordingBrowser, Session, SessionTable};
pub use smoke::smoke_test_browser;
pub use turnstile::{captcha_solver_is_implemented, turnstile_key_sequence, CdpKey};
pub use types::{ChallengeOutcome, ChallengeRequest, ChallengeSolution, Cookie, HttpMethod};
pub use ua::{strip_headless_from_ua, WEBDRIVER_STEALTH_SCRIPT, WINDOW_SIZE};
