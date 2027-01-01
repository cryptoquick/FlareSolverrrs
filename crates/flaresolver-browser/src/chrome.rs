//! Chromium flags from `utils.get_webdriver` minus default sandbox flags.
//! Binary search: CHROME_PATH, then chromium, chromium-browser, google-chrome.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use crate::config::env_chrome_no_sandbox;
use crate::error::{Error, ErrorKind, Result};
use crate::proxy::{proxy_launch, ProxyConfig, ProxyLaunch};

pub const CHROME_SEARCH_NAMES: &[&str] = &["chromium", "chromium-browser", "google-chrome"];

pub const SANDBOX_FLAGS: &[&str] = &["--no-sandbox", "--disable-setuid-sandbox"];

pub const DROP_SEQUENCE: &[&str] = &["Browser.close", "SIGTERM", "SIGKILL", "remove-profile"];

/// Drop waits this long for `Browser.close` before SIGTERM.
pub const BROWSER_CLOSE_DROP_TIMEOUT: Duration = Duration::from_secs(2);

/// Poll for `/tmp/.X11-unix/XN` this long after spawning Xvfb.
pub const XVFB_SOCKET_WAIT: Duration = Duration::from_secs(5);

pub const XVFB_DISPLAY_BASE: u32 = 90;
pub const XVFB_DISPLAY_MOD: u32 = 50;

pub const WINDOW_SIZE_FLAG: &str = "--window-size=1920,1080";

const DISABLED_FEATURES: &str = "LocalNetworkAccessChecks,OptimizationGuideOnDeviceModel,GlicActor,GlicActorUi,PromptAPIForGeminiNano,PromptAPIX,PromptAPINoTranslation,SummarizationAPIForGeminiNano,WriterAPIForGeminiNano,TranslationAPI,LanguageDetectionAPI,AIPromptAPI,AIRewriteAPI,AIWritingAssistant,AIGenerativeSuggestions,AIGeneratedFlags,AICompositionFeature,HistoryAI,TabOrganizer,SmartSuggestion";

pub const MEDIA_BLOCK_URLS: &[&str] = &[
    "*.png", "*.jpg", "*.jpeg", "*.gif", "*.webp", "*.bmp", "*.svg", "*.ico", "*.PNG", "*.JPG",
    "*.JPEG", "*.GIF", "*.WEBP", "*.BMP", "*.SVG", "*.ICO", "*.tiff", "*.tif", "*.jpe", "*.apng",
    "*.avif", "*.heic", "*.heif", "*.TIFF", "*.TIF", "*.JPE", "*.APNG", "*.AVIF", "*.HEIC",
    "*.HEIF", "*.css", "*.CSS", "*.woff", "*.woff2", "*.ttf", "*.otf", "*.eot", "*.WOFF",
    "*.WOFF2", "*.TTF", "*.OTF", "*.EOT",
];

#[derive(Debug, Clone)]
pub struct LaunchOptions {
    pub user_data_dir: Option<PathBuf>,
    pub no_sandbox: bool,
    pub lang: Option<String>,
    pub user_agent: Option<String>,
    pub proxy: Option<ProxyConfig>,
    pub proxy_extension_dir: Option<PathBuf>,
    pub disable_gpu_sandbox: bool,
    pub extra_args: Vec<String>,
}

impl Default for LaunchOptions {
    fn default() -> Self {
        Self {
            user_data_dir: None,
            no_sandbox: false,
            lang: None,
            user_agent: None,
            proxy: None,
            proxy_extension_dir: None,
            disable_gpu_sandbox: is_arm_arch(std::env::consts::ARCH),
            extra_args: Vec::new(),
        }
    }
}

/// Python `platform.machine().startswith(('arm', 'aarch'))`.
/// `std::env::consts::ARCH` is lowercase; accept mixed case too.
pub fn is_arm_arch(arch: &str) -> bool {
    let a = arch.to_ascii_lowercase();
    a.starts_with("arm") || a.starts_with("aarch")
}

/// Removes profile (and optional proxy extension dir) unless `disarm` is called after a successful launch.
pub struct LaunchCleanup {
    user_data_dir: PathBuf,
    extension_dir: Option<PathBuf>,
    armed: bool,
}

impl LaunchCleanup {
    pub fn new(user_data_dir: PathBuf, extension_dir: Option<PathBuf>) -> Self {
        Self {
            user_data_dir,
            extension_dir,
            armed: true,
        }
    }

    pub fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for LaunchCleanup {
    fn drop(&mut self) {
        if self.armed {
            abort_failed_launch(&self.user_data_dir, self.extension_dir.as_deref());
        }
    }
}

/// Called when spawn succeeds but DevToolsActivePort never appears (or later attach fails).
pub fn abort_failed_launch(user_data_dir: &Path, extension_dir: Option<&Path>) {
    remove_profile_dir(user_data_dir);
    if let Some(ext) = extension_dir {
        remove_profile_dir(ext);
    }
}

impl LaunchOptions {
    pub fn from_env() -> Self {
        Self {
            no_sandbox: env_chrome_no_sandbox(),
            lang: std::env::var("LANG").ok().filter(|s| !s.is_empty()),
            ..Self::default()
        }
    }
}

pub fn chromium_args(opts: &LaunchOptions) -> Vec<String> {
    // Do not add --headless or --headless=new. HEADLESS=true starts Xvfb on
    // Linux (utils.start_xvfb_display); Chrome --headless is detected.
    let mut args = vec![
        WINDOW_SIZE_FLAG.to_string(),
        "--disable-search-engine-choice-screen".into(),
        "--disable-dev-shm-usage".into(),
        "--no-zygote".into(),
        "--ignore-certificate-errors".into(),
        "--ignore-ssl-errors".into(),
    ];
    if opts.disable_gpu_sandbox {
        args.push("--disable-gpu-sandbox".into());
    }
    if opts.no_sandbox {
        for flag in SANDBOX_FLAGS {
            args.push((*flag).to_string());
        }
    }
    if let Some(lang) = &opts.lang {
        args.push(format!("--accept-lang={lang}"));
    }
    if let Some(ua) = &opts.user_agent {
        args.push(format!("--user-agent={ua}"));
    }

    let mut features = DISABLED_FEATURES.to_string();
    if let Some(proxy) = &opts.proxy {
        match proxy_launch(proxy) {
            ProxyLaunch::ServerArg(url) => args.push(format!("--proxy-server={url}")),
            ProxyLaunch::Extension(_) => {
                if let Some(dir) = &opts.proxy_extension_dir {
                    args.push(format!("--load-extension={}", dir.display()));
                    features = format!("DisableLoadExtensionCommandLineSwitch,{features}");
                }
            }
        }
    }
    args.push(format!("--disable-features={features}"));
    args.extend(opts.extra_args.iter().cloned());
    args
}

pub fn resolve_chrome_path(
    chrome_path_env: Option<&str>,
    path_dirs: impl IntoIterator<Item = PathBuf>,
    is_ok: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    if let Some(p) = chrome_path_env {
        if !p.is_empty() {
            let pb = PathBuf::from(p);
            if is_ok(&pb) {
                return Some(pb);
            }
        }
    }
    let dirs: Vec<PathBuf> = path_dirs.into_iter().collect();
    for name in CHROME_SEARCH_NAMES {
        for dir in &dirs {
            let cand = dir.join(name);
            if is_ok(&cand) {
                return Some(cand);
            }
        }
    }
    None
}

pub fn path_is_executable(path: &Path) -> bool {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        path.is_file()
            && path
                .metadata()
                .map(|m| m.permissions().mode() & 0o111 != 0)
                .unwrap_or(false)
    }
    #[cfg(not(unix))]
    {
        path.is_file()
    }
}

pub fn find_chrome_on_path() -> Option<PathBuf> {
    let env = std::env::var("CHROME_PATH").ok();
    let dirs = std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).collect::<Vec<_>>())
        .unwrap_or_default();
    resolve_chrome_path(env.as_deref(), dirs, path_is_executable)
}

pub fn make_profile_dir() -> Result<PathBuf> {
    let parent = std::env::var("RUNTIME_DIRECTORY")
        .map(PathBuf::from)
        .unwrap_or_else(|_| std::env::temp_dir());
    let dir = parent.join(format!("flaresolver-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

pub fn remove_profile_dir(path: &Path) {
    let _ = std::fs::remove_dir_all(path);
}

pub fn terminate_process_group(pid: u32) {
    #[cfg(unix)]
    unsafe {
        libc::kill(-(pid as i32), libc::SIGTERM);
    }
    let _ = pid;
}

pub fn kill_process_group(pid: u32) {
    #[cfg(unix)]
    unsafe {
        libc::kill(-(pid as i32), libc::SIGKILL);
    }
    let _ = pid;
}

pub fn shutdown_child_group(pid: u32, try_wait: impl FnMut() -> bool) {
    terminate_process_group(pid);
    let start = Instant::now();
    let mut try_wait = try_wait;
    while start.elapsed() < Duration::from_secs(3) {
        if try_wait() {
            return;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    kill_process_group(pid);
}

#[derive(Debug)]
pub struct Xvfb {
    child: Option<std::process::Child>,
    pub display: String,
}

impl Xvfb {
    pub fn start() -> Result<Self> {
        let display_num = xvfb_display_num(std::process::id());
        let display = format!(":{display_num}");
        let mut cmd = std::process::Command::new("Xvfb");
        cmd.args([&display, "-screen", "0", "1920x1080x24", "-ac"])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null());
        #[cfg(unix)]
        {
            use std::os::unix::process::CommandExt;
            cmd.process_group(0);
        }
        let mut child = cmd.spawn().map_err(|e| {
            Error::new(
                ErrorKind::Config,
                format!("Xvfb is required when HEADLESS=true: {e}"),
            )
        })?;
        let socket = x11_unix_socket_path(display_num);
        if let Err(e) = wait_for_x_socket_while(&socket, XVFB_SOCKET_WAIT, || {
            child.try_wait().ok().flatten().is_none()
        }) {
            let _ = child.kill();
            let _ = child.wait();
            return Err(e);
        }
        let xvfb = Self {
            child: Some(child),
            display,
        };
        std::env::set_var("DISPLAY", &xvfb.display);
        Ok(xvfb)
    }
}

impl Drop for Xvfb {
    fn drop(&mut self) {
        if let Some(child) = &self.child {
            kill_process_group(child.id());
        }
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

pub fn cdp_launch_args(user_data_dir: &Path, extra: &[String]) -> Vec<String> {
    let mut args = extra.to_vec();
    args.push(format!("--user-data-dir={}", user_data_dir.display()));
    args.push("--remote-debugging-port=0".into());
    args.push("--remote-allow-origins=*".into());
    args.push("about:blank".into());
    args
}

/// Exact Chrome argv used at spawn. HEADLESS is not a Chrome flag.
pub fn spawn_argv(opts: &LaunchOptions, user_data_dir: &Path) -> Vec<String> {
    cdp_launch_args(user_data_dir, &chromium_args(opts))
}

pub fn args_have_chrome_headless(args: &[String]) -> bool {
    args.iter()
        .any(|a| a == "--headless" || a.starts_with("--headless="))
}

pub fn xvfb_display_num(pid: u32) -> u32 {
    XVFB_DISPLAY_BASE + (pid % XVFB_DISPLAY_MOD)
}

pub fn x11_unix_socket_path(display_num: u32) -> PathBuf {
    PathBuf::from(format!("/tmp/.X11-unix/X{display_num}"))
}

pub fn wait_for_x_socket(path: &Path, timeout: Duration) -> Result<()> {
    wait_for_x_socket_while(path, timeout, || true)
}

pub fn wait_for_x_socket_while(
    path: &Path,
    timeout: Duration,
    mut still_running: impl FnMut() -> bool,
) -> Result<()> {
    let start = Instant::now();
    loop {
        if path.exists() {
            return Ok(());
        }
        if !still_running() {
            return Err(Error::new(
                ErrorKind::Config,
                format!("Xvfb exited before opening {}", path.display()),
            ));
        }
        if start.elapsed() >= timeout {
            return Err(Error::new(
                ErrorKind::Timeout,
                format!("timed out waiting for Xvfb socket {}", path.display()),
            ));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
}

/// Drop order: wait for Browser.close, then SIGTERM/SIGKILL, then remove-profile.
pub fn drop_shutdown_run(
    wait_close: impl FnOnce(),
    signals: impl FnOnce(),
    remove_profile: impl FnOnce(),
) {
    wait_close();
    signals();
    remove_profile();
}

/// Wait for a future from Chromium Drop without fire-and-forget spawn.
///
/// Uses a helper thread so a multi-thread runtime can still poll the CDP
/// reader. `recv_timeout` is the Drop timeout if the reader cannot run
/// (current-thread runtime).
pub fn block_on_in_drop<F>(fut: F, timeout: Duration)
where
    F: Future<Output = ()> + Send + 'static,
{
    let Ok(handle) = tokio::runtime::Handle::try_current() else {
        return;
    };
    let (tx, rx) = std::sync::mpsc::sync_channel(1);
    let t = timeout;
    let spawned = std::thread::Builder::new()
        .name("flaresolver-drop-browser-close".into())
        .spawn(move || {
            handle.block_on(async move {
                let _ = tokio::time::timeout(t, fut).await;
            });
            let _ = tx.send(());
        });
    if spawned.is_err() {
        return;
    }
    let _ = rx.recv_timeout(timeout.saturating_add(Duration::from_millis(200)));
}
