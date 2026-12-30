//! Failed launch after profile create must remove dirs. No Chromium.
//! Drop path waits Browser.close; HEADLESS uses Xvfb, not --headless.

use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use flaresolver_browser::{
    abort_failed_launch, args_have_chrome_headless, block_on_in_drop, chromium_args,
    drop_shutdown_run, env_headless, is_arm_arch, remove_profile_dir, should_start_xvfb,
    spawn_argv, wait_for_x_socket, wait_for_x_socket_while, x11_unix_socket_path, xvfb_display_num,
    ErrorKind, LaunchCleanup, LaunchOptions, BROWSER_CLOSE_DROP_TIMEOUT, DROP_SEQUENCE,
    XVFB_DISPLAY_BASE, XVFB_DISPLAY_MOD,
};

#[test]
fn armed_launch_cleanup_removes_profile_and_extension() {
    let base = std::env::temp_dir().join(format!("flaresolver-launch-fail-{}", std::process::id()));
    let profile = base.join("profile");
    let ext = base.join("ext");
    fs::create_dir_all(profile.join("Default")).unwrap();
    fs::create_dir_all(&ext).unwrap();
    fs::write(profile.join("DevToolsActivePort"), "0\n").unwrap();
    {
        let _guard = LaunchCleanup::new(profile.clone(), Some(ext.clone()));
    }
    assert!(!profile.exists(), "failed launch must remove user_data_dir");
    assert!(
        !ext.exists(),
        "failed launch must remove proxy extension dir"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn abort_failed_launch_removes_profile_and_extension() {
    let base =
        std::env::temp_dir().join(format!("flaresolver-abort-launch-{}", std::process::id()));
    let profile = base.join("profile");
    let ext = base.join("ext");
    fs::create_dir_all(profile.join("Default")).unwrap();
    fs::create_dir_all(&ext).unwrap();
    fs::write(profile.join("DevToolsActivePort"), "0\n").unwrap();
    abort_failed_launch(&profile, Some(&ext));
    assert!(
        !profile.exists(),
        "wait_devtools_active_port fail path must remove user_data_dir"
    );
    assert!(
        !ext.exists(),
        "wait_devtools_active_port fail path must remove proxy extension dir"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn disarmed_launch_cleanup_leaves_dirs() {
    let base = std::env::temp_dir().join(format!("flaresolver-launch-ok-{}", std::process::id()));
    let profile = base.join("profile");
    fs::create_dir_all(&profile).unwrap();
    {
        let mut guard = LaunchCleanup::new(profile.clone(), None);
        guard.disarm();
    }
    assert!(
        profile.exists(),
        "successful launch keeps the profile for Chromium Drop"
    );
    let _ = fs::remove_dir_all(&base);
}

#[test]
fn arm_arch_matches_python_startswith_arm_or_aarch() {
    assert!(is_arm_arch("arm"));
    assert!(is_arm_arch("armv7"));
    assert!(is_arm_arch("armv7l"));
    assert!(is_arm_arch("aarch64"));
    assert!(is_arm_arch("aarch64_be"));
    assert!(!is_arm_arch("x86_64"));
    assert!(!is_arm_arch("x86"));
    assert!(!is_arm_arch("riscv64"));
}

#[test]
fn armv7_gets_disable_gpu_sandbox_flag() {
    let opts = LaunchOptions {
        disable_gpu_sandbox: is_arm_arch("armv7"),
        ..LaunchOptions::default()
    };
    let args = chromium_args(&opts);
    assert!(args.iter().any(|a| a == "--disable-gpu-sandbox"));
}

#[test]
fn default_gpu_sandbox_follows_host_arch() {
    let args = chromium_args(&LaunchOptions::default());
    let has = args.iter().any(|a| a == "--disable-gpu-sandbox");
    assert_eq!(has, is_arm_arch(std::env::consts::ARCH));
}

#[test]
fn spawn_flags_omit_headless_when_headless_env_true() {
    let prev = std::env::var_os("HEADLESS");
    std::env::set_var("HEADLESS", "true");
    assert!(env_headless(), "HEADLESS=true must enable env_headless");
    assert!(
        should_start_xvfb(true, false),
        "Linux HEADLESS=true starts Xvfb, not Chrome --headless"
    );
    assert!(
        !should_start_xvfb(true, true),
        "Windows does not start Xvfb"
    );
    assert!(!should_start_xvfb(false, false));
    let args = spawn_argv(&LaunchOptions::default(), Path::new("/tmp/flaresolver-ud"));
    assert!(
        !args_have_chrome_headless(&args),
        "HEADLESS=true must not put --headless or --headless=new on Chrome argv, got {args:?}"
    );
    assert!(!args.iter().any(|a| a == "--headless"));
    assert!(!args.iter().any(|a| a == "--headless=new"));
    match prev {
        Some(v) => std::env::set_var("HEADLESS", v),
        None => std::env::remove_var("HEADLESS"),
    }
}

#[test]
fn xvfb_display_formula_is_90_plus_pid_mod_50() {
    assert_eq!(XVFB_DISPLAY_BASE, 90);
    assert_eq!(XVFB_DISPLAY_MOD, 50);
    assert_eq!(xvfb_display_num(0), 90);
    assert_eq!(xvfb_display_num(1), 91);
    assert_eq!(xvfb_display_num(49), 139);
    assert_eq!(xvfb_display_num(50), 90);
    assert_eq!(x11_unix_socket_path(90), Path::new("/tmp/.X11-unix/X90"));
    assert_eq!(
        x11_unix_socket_path(xvfb_display_num(1)),
        Path::new("/tmp/.X11-unix/X91")
    );
}

#[test]
fn wait_for_x_socket_returns_when_path_exists() {
    let dir = std::env::temp_dir().join(format!("flaresolver-x-sock-{}", std::process::id()));
    let _ = fs::create_dir_all(&dir);
    let path = dir.join("X91");
    let _ = fs::remove_file(&path);
    let p = path.clone();
    std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(40));
        fs::write(&p, b"").unwrap();
    });
    wait_for_x_socket(&path, Duration::from_secs(2)).unwrap();
    assert!(path.exists());
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn wait_for_x_socket_times_out_with_error() {
    let path = std::env::temp_dir().join(format!("flaresolver-no-x-socket-{}", std::process::id()));
    let _ = fs::remove_file(&path);
    let err = wait_for_x_socket(&path, Duration::from_millis(60)).unwrap_err();
    assert_eq!(err.kind, ErrorKind::Timeout);
    assert!(
        err.message.contains("timed out waiting for Xvfb socket"),
        "{}",
        err.message
    );
    assert!(
        err.message.contains(&path.display().to_string()),
        "{}",
        err.message
    );
}

#[test]
fn wait_for_x_socket_errors_if_xvfb_exits() {
    let path = std::env::temp_dir().join(format!("flaresolver-x-gone-{}", std::process::id()));
    let err = wait_for_x_socket_while(&path, Duration::from_secs(2), || false).unwrap_err();
    assert_eq!(err.kind, ErrorKind::Config);
    assert!(
        err.message.contains("Xvfb exited before opening"),
        "{}",
        err.message
    );
}

#[test]
fn chromium_drop_path_waits_close_then_term_kill_then_profile() {
    let base = std::env::temp_dir().join(format!("flaresolver-drop-seq-{}", std::process::id()));
    let profile = base.join("profile");
    fs::create_dir_all(&profile).unwrap();
    let steps = Mutex::new(Vec::new());
    drop_shutdown_run(
        || {
            std::thread::sleep(Duration::from_millis(40));
            steps.lock().unwrap().push("Browser.close".to_string());
        },
        || {
            assert!(
                profile.exists(),
                "must not remove profile until after signals"
            );
            let mut g = steps.lock().unwrap();
            assert_eq!(g.as_slice(), ["Browser.close"]);
            g.push("SIGTERM".into());
            g.push("SIGKILL".into());
        },
        || {
            remove_profile_dir(&profile);
            steps.lock().unwrap().push("remove-profile".into());
        },
    );
    assert!(!profile.exists(), "Drop must remove the profile");
    assert_eq!(
        *steps.lock().unwrap(),
        DROP_SEQUENCE
            .iter()
            .map(|s| s.to_string())
            .collect::<Vec<_>>(),
        "Drop must wait Browser.close then SIGTERM then SIGKILL then remove-profile"
    );
    let _ = fs::remove_dir_all(&base);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drop_block_on_waits_for_close_future() {
    assert_eq!(BROWSER_CLOSE_DROP_TIMEOUT, Duration::from_secs(2));
    let done = Arc::new(AtomicBool::new(false));
    let d = done.clone();
    block_on_in_drop(
        async move {
            tokio::time::sleep(Duration::from_millis(50)).await;
            d.store(true, Ordering::SeqCst);
        },
        Duration::from_secs(2),
    );
    assert!(
        done.load(Ordering::SeqCst),
        "Chromium Drop must wait for Browser.close, not fire-and-forget"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn drop_block_on_times_out_instead_of_waiting_forever() {
    let start = std::time::Instant::now();
    block_on_in_drop(
        async {
            tokio::time::sleep(Duration::from_secs(30)).await;
        },
        Duration::from_millis(80),
    );
    let elapsed = start.elapsed();
    assert!(
        elapsed < Duration::from_secs(3),
        "Drop Browser.close wait must use a short timeout, elapsed {elapsed:?}"
    );
    assert!(
        elapsed >= Duration::from_millis(50),
        "must actually wait up to the timeout, elapsed {elapsed:?}"
    );
}
