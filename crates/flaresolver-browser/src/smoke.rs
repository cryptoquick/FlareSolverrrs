//! Upstream documents TEST_URL and never fetches it. This crate does.

use crate::config::test_url_from_env;
use crate::error::Result;
use crate::page::{Chromium, PageSession};
use crate::ua::strip_headless_from_ua;
use crate::LaunchOptions;

pub async fn smoke_test_browser() -> Result<String> {
    let url = test_url_from_env();
    let mut chrome = Chromium::launch(LaunchOptions::from_env()).await?;
    chrome.navigate(&url).await?;
    let ua = strip_headless_from_ua(&chrome.user_agent().await?);
    chrome.shutdown().await?;
    Ok(ua)
}
