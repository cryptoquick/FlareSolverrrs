//! Session TTL recreate and drop, without a live browser.

use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

use flaresolver_browser::{
    remove_profile_dir, BrowserHandle, RecordingBrowser, SessionTable, DROP_SEQUENCE,
};

#[test]
fn drop_sequence_is_term_then_kill_then_profile() {
    assert_eq!(
        DROP_SEQUENCE,
        ["Browser.close", "SIGTERM", "SIGKILL", "remove-profile"]
    );
}

#[tokio::test]
async fn create_is_idempotent() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut table = SessionTable::new();
    let c = calls.clone();
    let (id, fresh) = table
        .create_with(Some("abc".into()), false, || {
            c.fetch_add(1, Ordering::SeqCst);
            Ok(1u8)
        })
        .await
        .unwrap();
    assert_eq!(id, "abc");
    assert!(fresh);
    let c = calls.clone();
    let (id2, fresh2) = table
        .create_with(Some("abc".into()), false, || {
            c.fetch_add(1, Ordering::SeqCst);
            Ok(2u8)
        })
        .await
        .unwrap();
    assert_eq!(id2, "abc");
    assert!(!fresh2);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(table.session_ids(), vec!["abc".to_string()]);
}

#[tokio::test]
async fn force_new_rebuilds() {
    let calls = Arc::new(AtomicUsize::new(0));
    let mut table = SessionTable::new();
    let c = calls.clone();
    table
        .create_with(Some("s".into()), false, || {
            c.fetch_add(1, Ordering::SeqCst);
            Ok(1u8)
        })
        .await
        .unwrap();
    let c = calls.clone();
    let (_, fresh) = table
        .create_with(Some("s".into()), true, || {
            c.fetch_add(1, Ordering::SeqCst);
            Ok(2u8)
        })
        .await
        .unwrap();
    assert!(fresh);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn ttl_expiry_recreates() {
    let mut table = SessionTable::new();
    table
        .create_with(Some("s".into()), false, || Ok(1u8))
        .await
        .unwrap();
    std::thread::sleep(Duration::from_millis(5));
    let (_, fresh) = table
        .get_or_recreate("s", Some(Duration::from_millis(1)), || Ok(9u8))
        .await
        .unwrap();
    assert!(fresh);
}

#[tokio::test]
async fn ttl_fresh_reuses() {
    let mut table = SessionTable::new();
    table
        .create_with(Some("s".into()), false, || Ok(1u8))
        .await
        .unwrap();
    let (_, fresh) = table
        .get_or_recreate("s", Some(Duration::from_secs(60)), || Ok(9u8))
        .await
        .unwrap();
    assert!(!fresh);
}

#[tokio::test]
async fn destroy_unknown_is_false() {
    let mut table: SessionTable<u8> = SessionTable::new();
    table
        .create_with(Some("s".into()), false, || Ok(1u8))
        .await
        .unwrap();
    assert!(table.destroy("s").await);
    assert!(!table.destroy("s").await);
    assert!(table.session_ids().is_empty());
}

#[test]
fn remove_profile_dir_deletes_tree() {
    let dir = std::env::temp_dir().join(format!("flaresolver-test-{}", std::process::id()));
    fs::create_dir_all(dir.join("Default")).unwrap();
    fs::write(dir.join("DevToolsActivePort"), "0\n").unwrap();
    remove_profile_dir(&dir);
    assert!(!dir.exists());
}

struct DropCounter(Arc<AtomicUsize>);
impl Drop for DropCounter {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}
impl BrowserHandle for DropCounter {}

#[tokio::test]
async fn destroy_runs_browser_close_then_term_kill_then_profile() {
    let mut table = SessionTable::new();
    let browser = RecordingBrowser::new();
    let steps = browser.steps.clone();
    let async_n = browser.async_shutdowns.clone();
    table
        .create_with(Some("s".into()), false, || Ok(browser))
        .await
        .unwrap();
    assert_eq!(async_n.load(Ordering::SeqCst), 0);
    assert!(table.destroy("s").await);
    assert_eq!(
        async_n.load(Ordering::SeqCst),
        1,
        "destroy must call async shutdown, not only Drop or DROP_SEQUENCE constants"
    );
    assert_eq!(
        *steps.lock().unwrap(),
        DROP_SEQUENCE
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        "destroy must run Browser.close then SIGTERM then SIGKILL then remove-profile"
    );
}

#[tokio::test]
async fn destroy_runs_browser_drop() {
    let n = Arc::new(AtomicUsize::new(0));
    let mut table = SessionTable::new();
    let n2 = n.clone();
    table
        .create_with(Some("s".into()), false, || Ok(DropCounter(n2)))
        .await
        .unwrap();
    assert_eq!(n.load(Ordering::SeqCst), 0);
    table.destroy("s").await;
    assert_eq!(n.load(Ordering::SeqCst), 1);
}
