#![cfg(feature = "browser-e2e")]

use flaresolver_browser::{smoke_test_browser, test_url_from_env};

#[tokio::test]
#[ignore]
async fn smoke_navigates_to_test_url() {
    let url = test_url_from_env();
    assert!(
        !url.is_empty(),
        "TEST_URL must be set to a local static file for e2e"
    );
    smoke_test_browser()
        .await
        .expect("chromium smoke against TEST_URL");
}
