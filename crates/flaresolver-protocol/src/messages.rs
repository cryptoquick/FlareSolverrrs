//! Exact FlareSolverr 3.5.2 strings from `src/dtos.py`, `src/flaresolverr_service.py`, and `src/tests.py`.

/// JSON `version` field. Crate Cargo version stays 0.1.0.
pub const FLARESOLVERR_VERSION: &str = "3.5.2";

pub const STATUS_OK: &str = "ok";
pub const STATUS_ERROR: &str = "error";

pub const MSG_READY: &str = "FlareSolverr is ready!";
pub const MSG_SESSION_CREATED: &str = "Session created successfully.";
pub const MSG_SESSION_EXISTS: &str = "Session already exists.";
pub const MSG_SESSION_REMOVED: &str = "The session has been removed.";
pub const MSG_CHALLENGE_SOLVED: &str = "Challenge solved!";
pub const MSG_CHALLENGE_NOT_DETECTED: &str = "Challenge not detected!";

pub const ERR_CMD_MANDATORY: &str = "Request parameter 'cmd' is mandatory.";
pub const ERR_GET_URL_MANDATORY: &str =
    "Request parameter 'url' is mandatory in 'request.get' command.";
pub const ERR_GET_POST_BODY: &str = "Cannot use 'postBody' when sending a GET request.";
pub const ERR_POST_DATA_MANDATORY: &str =
    "Request parameter 'postData' is mandatory in 'request.post' command.";
pub const ERR_SESSION_MISSING: &str = "The session doesn't exist.";
pub const ERR_URL_SCHEME: &str = "Request parameter 'url' must use http or https.";

pub const DEFAULT_MAX_TIMEOUT_MS: u64 = 60_000;

pub const CMD_SESSIONS_CREATE: &str = "sessions.create";
pub const CMD_SESSIONS_LIST: &str = "sessions.list";
pub const CMD_SESSIONS_DESTROY: &str = "sessions.destroy";
pub const CMD_REQUEST_GET: &str = "request.get";
pub const CMD_REQUEST_POST: &str = "request.post";

pub fn err_cmd_invalid(cmd: &str) -> String {
    format!("Request parameter 'cmd' = '{cmd}' is invalid.")
}

/// Python: `int(req.maxTimeout) / 1000` then `f'... Timeout after {timeout} seconds.'`
pub fn err_timeout_after_ms(max_timeout_ms: u64) -> String {
    let timeout = (max_timeout_ms as f64) / 1000.0;
    format!("Error solving the challenge. Timeout after {timeout:?} seconds.")
}

pub fn wrap_error(inner: &str) -> String {
    format!("Error: {inner}")
}

pub fn wrap_challenge_error(inner: &str) -> String {
    let flat = inner.replace('\n', "\\n");
    format!("Error solving the challenge. {flat}")
}
