//! FlareSolverr 3.5.2 JSON field names, defaults, and error strings.
//! Observed red is `nix run nixpkgs#just -- test` on surmount-1.

use flaresolver_protocol::{
    body_has_proxy, check_url_scheme, merge_env_proxy, ChallengeResolutionResult, Cookie,
    HealthResponse, HttpErrorBody, IndexResponse, Proxy, V1Request, V1Response,
    DEFAULT_MAX_TIMEOUT_MS, ERR_CMD_MANDATORY, ERR_GET_POST_BODY, ERR_GET_URL_MANDATORY,
    ERR_POST_DATA_MANDATORY, ERR_SESSION_MISSING, ERR_URL_SCHEME, FLARESOLVERR_VERSION,
    MSG_CHALLENGE_NOT_DETECTED, MSG_CHALLENGE_SOLVED, MSG_READY, MSG_SESSION_CREATED,
    MSG_SESSION_EXISTS, MSG_SESSION_REMOVED, STATUS_ERROR, STATUS_OK,
};
use serde_json::json;

#[test]
fn request_camel_case_json_keys() {
    let raw = json!({
        "cmd": "request.get",
        "url": "https://www.google.com",
        "maxTimeout": 10,
        "postData": "a=b",
        "returnOnlyCookies": true,
        "returnScreenshot": false,
        "waitInSeconds": 2,
        "disableMedia": true,
        "userAgent": "ignored",
        "returnRawHtml": false,
        "download": true,
        "session": "abc",
        "session_ttl_minutes": 5,
        "tabs_till_verify": 3,
        "cookies": [{"name": "n", "value": "v"}],
        "headers": [{"name": "x", "value": "y"}],
        "proxy": {"url": "http://127.0.0.1:8888", "username": "u", "password": "p"}
    });
    let req: V1Request = serde_json::from_value(raw).unwrap();
    assert_eq!(req.cmd.as_deref(), Some("request.get"));
    assert_eq!(req.url.as_deref(), Some("https://www.google.com"));
    assert_eq!(req.max_timeout, Some(10));
    assert_eq!(req.post_data.as_deref(), Some("a=b"));
    assert_eq!(req.return_only_cookies, Some(true));
    assert_eq!(req.return_screenshot, Some(false));
    assert_eq!(req.wait_in_seconds, Some(2));
    assert_eq!(req.disable_media, Some(true));
    assert_eq!(req.user_agent.as_deref(), Some("ignored"));
    assert_eq!(req.return_raw_html, Some(false));
    assert_eq!(req.download, Some(true));
    assert_eq!(req.session.as_deref(), Some("abc"));
    assert_eq!(req.session_ttl_minutes, Some(5));
    assert_eq!(req.tabs_till_verify, Some(3));
    assert_eq!(req.cookies.as_ref().unwrap()[0].name, "n");
    assert_eq!(req.proxy.as_ref().unwrap().url, "http://127.0.0.1:8888");
}

#[test]
fn request_roundtrip_preserves_python_keys() {
    let req = V1Request {
        cmd: Some("request.post".into()),
        url: Some("https://httpbin.org/post".into()),
        max_timeout: Some(60000),
        post_data: Some("a=b&c=d".into()),
        return_only_cookies: Some(false),
        session_ttl_minutes: Some(1),
        tabs_till_verify: Some(1),
        ..V1Request::default()
    };
    let v = serde_json::to_value(&req).unwrap();
    assert!(v.get("maxTimeout").is_some());
    assert!(v.get("postData").is_some());
    assert!(v.get("returnOnlyCookies").is_some());
    assert!(v.get("session_ttl_minutes").is_some());
    assert!(v.get("tabs_till_verify").is_some());
    assert!(v.get("max_timeout").is_none());
    assert!(v.get("post_data").is_none());
}

#[test]
fn max_timeout_default_when_missing() {
    let req: V1Request = serde_json::from_value(json!({"cmd": "request.get"})).unwrap();
    assert_eq!(req.max_timeout, None);
    assert_eq!(req.effective_max_timeout_ms(), DEFAULT_MAX_TIMEOUT_MS);
    assert_eq!(DEFAULT_MAX_TIMEOUT_MS, 60000);
}

#[test]
fn max_timeout_default_when_less_than_one() {
    for n in [0_i64, -1, -100] {
        let req: V1Request =
            serde_json::from_value(json!({"cmd": "request.get", "maxTimeout": n})).unwrap();
        assert_eq!(req.effective_max_timeout_ms(), 60000);
    }
}

#[test]
fn max_timeout_kept_when_at_least_one() {
    let req: V1Request =
        serde_json::from_value(json!({"cmd": "request.get", "maxTimeout": 10})).unwrap();
    assert_eq!(req.effective_max_timeout_ms(), 10);
}

#[test]
fn max_timeout_truncates_json_float_like_python_int() {
    let req: V1Request =
        serde_json::from_value(json!({"cmd": "request.get", "maxTimeout": 10.9})).unwrap();
    assert_eq!(req.max_timeout, Some(10));
}

#[test]
fn get_post_data_error_string_is_python_exact() {
    assert_eq!(
        ERR_GET_POST_BODY,
        "Cannot use 'postBody' when sending a GET request."
    );
    let req: V1Request = serde_json::from_value(json!({
        "cmd": "request.get",
        "url": "https://www.google.com",
        "postData": "a=b"
    }))
    .unwrap();
    assert_eq!(req.validate_get().unwrap_err(), ERR_GET_POST_BODY);
}

#[test]
fn get_missing_url_error_string_is_python_exact() {
    assert_eq!(
        ERR_GET_URL_MANDATORY,
        "Request parameter 'url' is mandatory in 'request.get' command."
    );
    let req: V1Request = serde_json::from_value(json!({"cmd": "request.get"})).unwrap();
    assert_eq!(req.validate_get().unwrap_err(), ERR_GET_URL_MANDATORY);
}

#[test]
fn post_missing_post_data_error_string_is_python_exact() {
    assert_eq!(
        ERR_POST_DATA_MANDATORY,
        "Request parameter 'postData' is mandatory in 'request.post' command."
    );
    let req: V1Request = serde_json::from_value(json!({"cmd": "request.post"})).unwrap();
    assert_eq!(req.validate_post().unwrap_err(), ERR_POST_DATA_MANDATORY);
}

#[test]
fn cmd_messages_match_python() {
    assert_eq!(ERR_CMD_MANDATORY, "Request parameter 'cmd' is mandatory.");
    assert_eq!(
        flaresolver_protocol::err_cmd_invalid("request.bad"),
        "Request parameter 'cmd' = 'request.bad' is invalid."
    );
    assert_eq!(ERR_SESSION_MISSING, "The session doesn't exist.");
    assert_eq!(MSG_SESSION_CREATED, "Session created successfully.");
    assert_eq!(MSG_SESSION_EXISTS, "Session already exists.");
    assert_eq!(MSG_SESSION_REMOVED, "The session has been removed.");
    assert_eq!(MSG_CHALLENGE_SOLVED, "Challenge solved!");
    assert_eq!(MSG_CHALLENGE_NOT_DETECTED, "Challenge not detected!");
    assert_eq!(MSG_READY, "FlareSolverr is ready!");
    assert_eq!(STATUS_OK, "ok");
    assert_eq!(STATUS_ERROR, "error");
    assert_eq!(FLARESOLVERR_VERSION, "3.5.2");
}

#[test]
fn timeout_message_matches_python_float_repr() {
    assert_eq!(
        flaresolver_protocol::err_timeout_after_ms(10),
        "Error solving the challenge. Timeout after 0.01 seconds."
    );
    assert_eq!(
        flaresolver_protocol::err_timeout_after_ms(60000),
        "Error solving the challenge. Timeout after 60.0 seconds."
    );
}

#[test]
fn scheme_allowlist_rejects_file_and_chrome() {
    assert_eq!(
        ERR_URL_SCHEME,
        "Request parameter 'url' must use http or https."
    );
    assert_eq!(
        check_url_scheme("file:///etc/passwd").unwrap_err(),
        ERR_URL_SCHEME
    );
    assert_eq!(
        check_url_scheme("chrome://settings").unwrap_err(),
        ERR_URL_SCHEME
    );
    assert_eq!(
        check_url_scheme("chrome-extension://abc").unwrap_err(),
        ERR_URL_SCHEME
    );
    assert!(check_url_scheme("http://example.com").is_ok());
    assert!(check_url_scheme("https://nowsecure.nl/").is_ok());
    assert!(check_url_scheme("HTTPS://Example.COM").is_ok());
}

#[test]
fn index_and_health_json_keys() {
    let index = IndexResponse {
        msg: MSG_READY.to_string(),
        version: FLARESOLVERR_VERSION.to_string(),
        user_agent: "Mozilla/5.0 Chrome/120.0.0.0".into(),
    };
    let v = serde_json::to_value(&index).unwrap();
    assert_eq!(v["msg"], MSG_READY);
    assert_eq!(v["version"], "3.5.2");
    assert!(v.get("userAgent").is_some());
    assert!(v.get("user_agent").is_none());

    let health = HealthResponse {
        status: STATUS_OK.to_string(),
    };
    let v = serde_json::to_value(&health).unwrap();
    assert_eq!(v, json!({"status": "ok"}));
}

#[test]
fn not_found_json_shape_matches_bottle() {
    let body = HttpErrorBody::not_found("/wrong");
    let v = serde_json::to_value(&body).unwrap();
    assert_eq!(v["error"], "Not found: '/wrong'");
    assert_eq!(v["status_code"], 404);
}

#[test]
fn v1_error_json_skips_null_optional_fields() {
    let res = V1Response {
        status: Some(STATUS_ERROR.to_string()),
        message: Some("Error: Request parameter 'cmd' = 'request.bad' is invalid.".into()),
        start_timestamp: Some(1_594_872_947_467),
        end_timestamp: Some(1_594_872_949_617),
        version: Some(FLARESOLVERR_VERSION.to_string()),
        error_500: true,
        ..V1Response::default()
    };
    let v = serde_json::to_value(&res).unwrap();
    assert_eq!(v["status"], "error");
    assert_eq!(v["version"], "3.5.2");
    assert!(v.get("startTimestamp").is_some());
    assert!(v.get("endTimestamp").is_some());
    assert!(v.get("session").is_none());
    assert!(v.get("sessions").is_none());
    assert!(v.get("solution").is_none());
    assert!(v.get("error_500").is_none());
    assert!(v.get("__error_500__").is_none());
}

#[test]
fn solution_json_keys_match_python() {
    let sol = ChallengeResolutionResult {
        url: Some("https://www.google.com".into()),
        status: Some(200),
        headers: Some(json!({})),
        response: Some("<html></html>".into()),
        cookies: Some(vec![Cookie {
            name: "NID".into(),
            value: "x".into(),
            domain: Some(".google.com".into()),
            path: Some("/".into()),
            expires: Some(1610684149.307722),
            http_only: Some(true),
            secure: Some(true),
            session: Some(false),
            same_site: Some("None".into()),
            ..Cookie::default()
        }]),
        user_agent: Some("Chrome/120".into()),
        screenshot: None,
        turnstile_token: None,
    };
    let v = serde_json::to_value(&sol).unwrap();
    assert!(v.get("userAgent").is_some());
    assert!(v.get("turnstile_token").is_none());
    assert_eq!(v["cookies"][0]["httpOnly"], true);
    assert_eq!(v["cookies"][0]["sameSite"], "None");
}

#[test]
fn proxy_env_merge_when_body_has_no_proxy() {
    let mut body = json!({"cmd": "request.get", "url": "https://www.google.com"});
    assert!(!body_has_proxy(&body));
    merge_env_proxy(&mut body, Some("http://127.0.0.1:8080"), None, None);
    assert_eq!(body["proxy"]["url"], "http://127.0.0.1:8080");
    assert!(body["proxy"].get("username").is_none());

    let mut body = json!({"cmd": "request.get"});
    merge_env_proxy(
        &mut body,
        Some("http://127.0.0.1:8080"),
        Some("testuser"),
        Some("testpass"),
    );
    assert_eq!(body["proxy"]["username"], "testuser");
    assert_eq!(body["proxy"]["password"], "testpass");
}

#[test]
fn proxy_env_does_not_overwrite_body_proxy() {
    let mut body = json!({
        "cmd": "request.get",
        "proxy": {"url": "http://body:1"}
    });
    merge_env_proxy(&mut body, Some("http://env:1"), None, None);
    assert_eq!(body["proxy"]["url"], "http://body:1");
}

#[test]
fn empty_proxy_object_is_present_like_python() {
    let body = json!({"proxy": {}});
    assert!(body_has_proxy(&body));
}

#[test]
fn wrap_error_prefixes_like_controller() {
    assert_eq!(
        flaresolver_protocol::wrap_error(ERR_GET_POST_BODY),
        "Error: Cannot use 'postBody' when sending a GET request."
    );
}

#[test]
fn proxy_struct_fields() {
    let p: Proxy = serde_json::from_value(json!({"url": "socks5://127.0.0.1:1080"})).unwrap();
    assert_eq!(p.url, "socks5://127.0.0.1:1080");
    assert!(p.username.is_none());
}

#[test]
fn sessions_list_message_is_empty_string() {
    let res = V1Response {
        status: Some(STATUS_OK.to_string()),
        message: Some(String::new()),
        sessions: Some(vec!["a".into()]),
        ..V1Response::default()
    };
    let v = serde_json::to_value(&res).unwrap();
    assert_eq!(v["message"], "");
    assert_eq!(v["sessions"], json!(["a"]));
}
