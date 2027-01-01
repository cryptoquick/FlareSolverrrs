//! Proxy flag vs extension, and sandbox flags.

use flaresolver_browser::{
    chromium_args, env_truthy, proxy_launch, LaunchOptions, ProxyConfig, ProxyLaunch, SANDBOX_FLAGS,
};

#[test]
fn url_only_http_uses_proxy_server_flag() {
    let p = ProxyConfig {
        url: "http://127.0.0.1:8888".into(),
        username: None,
        password: None,
    };
    match proxy_launch(&p) {
        ProxyLaunch::ServerArg(u) => assert_eq!(u, "http://127.0.0.1:8888"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn socks_url_only_uses_proxy_server_flag() {
    let p = ProxyConfig {
        url: "socks5://127.0.0.1:1080".into(),
        username: None,
        password: None,
    };
    match proxy_launch(&p) {
        ProxyLaunch::ServerArg(u) => assert_eq!(u, "socks5://127.0.0.1:1080"),
        other => panic!("{other:?}"),
    }
}

#[test]
fn authenticated_http_uses_json_encoded_extension() {
    let p = ProxyConfig {
        url: "http://proxy.example:8080".into(),
        username: Some(r#"user";alert(1)"#.into()),
        password: Some("p@ss\n".into()),
    };
    match proxy_launch(&p) {
        ProxyLaunch::Extension(files) => {
            let user_json = serde_json::to_string(r#"user";alert(1)"#).unwrap();
            let pass_json = serde_json::to_string("p@ss\n").unwrap();
            assert!(
                files.background_js.contains(&user_json),
                "username must be JSON-encoded"
            );
            assert!(files.background_js.contains(&pass_json));
            assert!(files
                .background_js
                .contains(&serde_json::to_string("http").unwrap()));
            assert!(files
                .background_js
                .contains(&serde_json::to_string("proxy.example").unwrap()));
            assert!(files.background_js.contains("8080"));
            assert!(files.manifest_json.contains("\"manifest_version\": 3"));
            assert!(files.manifest_json.contains("webRequestAuthProvider"));
            assert!(files.manifest_json.contains("service_worker"));
            assert!(!files.background_js.contains(r#"username: user";alert(1)"#));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn authenticated_http_default_ports_are_80_and_443_not_null() {
    for (url, port) in [
        ("http://proxy.example", "80"),
        ("http://proxy.example:80", "80"),
        ("https://proxy.example", "443"),
        ("https://proxy.example:443", "443"),
    ] {
        let p = ProxyConfig {
            url: url.into(),
            username: Some("u".into()),
            password: Some("p".into()),
        };
        match proxy_launch(&p) {
            ProxyLaunch::Extension(files) => {
                assert!(
                    !files.background_js.contains("port: null"),
                    "{url} must not JSON-null the port, got {}",
                    files.background_js
                );
                assert!(
                    files.background_js.contains(&format!("port: {port}")),
                    "{url} expected port {port} in {}",
                    files.background_js
                );
            }
            other => panic!("{url}: {other:?}"),
        }
    }
}

#[test]
fn username_without_password_is_url_only() {
    let p = ProxyConfig {
        url: "http://127.0.0.1:8888".into(),
        username: Some("u".into()),
        password: None,
    };
    assert!(matches!(proxy_launch(&p), ProxyLaunch::ServerArg(_)));
}

#[test]
fn default_args_do_not_include_sandbox_escape() {
    let args = chromium_args(&LaunchOptions::default());
    for flag in SANDBOX_FLAGS {
        assert!(
            !args.iter().any(|a| a == flag),
            "default args must not contain {flag}, got {args:?}"
        );
    }
    assert!(args.iter().any(|a| a == "--window-size=1920,1080"));
}

#[test]
fn chrome_no_sandbox_adds_escape_hatch() {
    let opts = LaunchOptions {
        no_sandbox: true,
        ..LaunchOptions::default()
    };
    let args = chromium_args(&opts);
    for flag in SANDBOX_FLAGS {
        assert!(args.iter().any(|a| a == flag), "missing {flag} in {args:?}");
    }
}

#[test]
fn env_truthy_matches_python_equals_true() {
    assert!(env_truthy("true"));
    assert!(env_truthy("TRUE"));
    assert!(!env_truthy("1"));
    assert!(!env_truthy("yes"));
    assert!(!env_truthy("false"));
}

#[test]
fn proxy_server_flag_is_prefixed() {
    let opts = LaunchOptions {
        proxy: Some(ProxyConfig {
            url: "http://127.0.0.1:8888".into(),
            username: None,
            password: None,
        }),
        ..LaunchOptions::default()
    };
    let args = chromium_args(&opts);
    assert!(args
        .iter()
        .any(|a| a == "--proxy-server=http://127.0.0.1:8888"));
    assert!(!args.iter().any(|a| a.contains("--load-extension")));
}

#[test]
fn authenticated_proxy_loads_extension_not_proxy_server() {
    let opts = LaunchOptions {
        proxy: Some(ProxyConfig {
            url: "http://127.0.0.1:8888".into(),
            username: Some("u".into()),
            password: Some("p".into()),
        }),
        proxy_extension_dir: Some("/tmp/fake-proxy-ext".into()),
        ..LaunchOptions::default()
    };
    let args = chromium_args(&opts);
    assert!(args
        .iter()
        .any(|a| a == "--load-extension=/tmp/fake-proxy-ext"));
    assert!(!args.iter().any(|a| a.starts_with("--proxy-server=")));
    assert!(args
        .iter()
        .any(|a| a.contains("DisableLoadExtensionCommandLineSwitch")));
}
