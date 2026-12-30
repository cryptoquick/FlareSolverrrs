//! `src/flaresolverr_service.py` command dispatch.

use std::time::Duration;

use flaresolver_protocol::{
    check_url_scheme, err_cmd_invalid, err_timeout_after_ms, wrap_challenge_error, V1Request,
    V1Response, CMD_REQUEST_GET, CMD_REQUEST_POST, CMD_SESSIONS_CREATE, CMD_SESSIONS_DESTROY,
    CMD_SESSIONS_LIST, ERR_CMD_MANDATORY, ERR_SESSION_MISSING, FLARESOLVERR_VERSION,
    MSG_SESSION_CREATED, MSG_SESSION_EXISTS, MSG_SESSION_REMOVED, STATUS_ERROR, STATUS_OK,
};

use crate::factory::SolveMethod;
use crate::state::AppState;

pub async fn handle(state: &AppState, mut req: V1Request) -> V1Response {
    match handle_inner(state, &mut req).await {
        Ok(res) => res,
        Err(e) => V1Response {
            error_500: true,
            status: Some(STATUS_ERROR.to_string()),
            message: Some(format!("Error: {e}")),
            ..V1Response::default()
        },
    }
}

async fn handle_inner(state: &AppState, req: &mut V1Request) -> Result<V1Response, String> {
    if req.cmd.is_none() {
        return Err(ERR_CMD_MANDATORY.to_string());
    }
    if req.headers.is_some() {
        tracing::warn!("Request parameter 'headers' was removed in FlareSolverr v2.");
    }
    if req.user_agent.is_some() {
        tracing::warn!("Request parameter 'userAgent' was removed in FlareSolverr v2.");
    }
    req.normalize_max_timeout();

    let cmd = req.cmd.as_deref().unwrap();
    match cmd {
        CMD_SESSIONS_CREATE => cmd_sessions_create(state, req).await,
        CMD_SESSIONS_LIST => cmd_sessions_list(state).await,
        CMD_SESSIONS_DESTROY => cmd_sessions_destroy(state, req).await,
        CMD_REQUEST_GET => {
            req.validate_get()?;
            if let Some(url) = req.url.as_deref() {
                check_url_scheme(url)?;
            }
            resolve_challenge(state, req, SolveMethod::Get).await
        }
        CMD_REQUEST_POST => {
            req.validate_post()?;
            if let Some(url) = req.url.as_deref() {
                check_url_scheme(url)?;
            }
            resolve_challenge(state, req, SolveMethod::Post).await
        }
        other => Err(err_cmd_invalid(other)),
    }
}

async fn cmd_sessions_create(state: &AppState, req: &V1Request) -> Result<V1Response, String> {
    let (id, fresh) = state
        .sessions
        .create(
            req.session_id().map(|s| s.to_string()),
            req.proxy.as_ref(),
            false,
            state.factory.as_ref(),
        )
        .await?;
    let message = if fresh {
        MSG_SESSION_CREATED
    } else {
        MSG_SESSION_EXISTS
    };
    Ok(V1Response {
        status: Some(STATUS_OK.to_string()),
        message: Some(message.to_string()),
        session: Some(id),
        ..V1Response::default()
    })
}

async fn cmd_sessions_list(state: &AppState) -> Result<V1Response, String> {
    let sessions = state.sessions.list().await;
    Ok(V1Response {
        status: Some(STATUS_OK.to_string()),
        message: Some(String::new()),
        sessions: Some(sessions),
        ..V1Response::default()
    })
}

async fn cmd_sessions_destroy(state: &AppState, req: &V1Request) -> Result<V1Response, String> {
    let Some(id) = req.session_id() else {
        return Err(ERR_SESSION_MISSING.to_string());
    };
    if !state.sessions.destroy(id, state.factory.as_ref()).await {
        return Err(ERR_SESSION_MISSING.to_string());
    }
    Ok(V1Response {
        status: Some(STATUS_OK.to_string()),
        message: Some(MSG_SESSION_REMOVED.to_string()),
        ..V1Response::default()
    })
}

async fn resolve_challenge(
    state: &AppState,
    req: &V1Request,
    method: SolveMethod,
) -> Result<V1Response, String> {
    if req.return_raw_html.is_some() {
        tracing::warn!("Request parameter 'returnRawHtml' was removed in FlareSolverr v2.");
    }
    if req.download.is_some() {
        tracing::warn!("Request parameter 'download' was removed in FlareSolverr v2.");
    }

    let timeout_ms = req.effective_max_timeout_ms();
    let timeout = Duration::from_millis(timeout_ms);

    let work = async {
        if let Some(sid) = req.session_id() {
            let ttl = req
                .session_ttl_minutes
                .filter(|m| *m > 0)
                .map(|m| Duration::from_secs((m as u64) * 60));
            state
                .sessions
                .get_or_create(sid, ttl, state.factory.as_ref(), req.proxy.as_ref())
                .await?;
            state.factory.solve(Some(sid), req, method).await
        } else {
            state.factory.solve(None, req, method).await
        }
    };

    let challenge = match tokio::time::timeout(timeout, work).await {
        Ok(Ok(c)) => c,
        Ok(Err(e)) => return Err(wrap_challenge_error(&e)),
        Err(_) => return Err(err_timeout_after_ms(timeout_ms)),
    };

    if challenge.status.as_deref() != Some(STATUS_OK) {
        return Err(wrap_challenge_error(
            challenge.message.as_deref().unwrap_or("unknown"),
        ));
    }

    Ok(V1Response {
        status: Some(STATUS_OK.to_string()),
        message: challenge.message,
        solution: challenge.result,
        version: Some(FLARESOLVERR_VERSION.to_string()),
        ..V1Response::default()
    })
}
