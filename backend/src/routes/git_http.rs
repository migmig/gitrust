use axum::{
    body::{to_bytes, Body},
    extract::{Path, Request, State},
    http::{header, HeaderMap, HeaderName, HeaderValue, Method, StatusCode, Uri},
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use base64::{engine::general_purpose, Engine as _};
use std::sync::Arc;
use tokio::{
    io::AsyncWriteExt,
    process::Command,
};

use crate::{auth, AppState};

const MAX_GIT_REQUEST_BODY: usize = 100 * 1024 * 1024;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/:owner/:name.git/info/refs", get(info_refs))
        .route("/:owner/:name.git/git-upload-pack", post(upload_pack))
        .route("/:owner/:name.git/git-receive-pack", post(receive_pack))
}

#[derive(Clone)]
struct AccessContext {
    user_id: String,
    username: String,
    is_admin: bool,
}

enum GitAction {
    Read,
    Write,
}

async fn info_refs(
    State(state): State<Arc<AppState>>,
    Path((owner, name)): Path<(String, String)>,
    request: Request,
) -> Response {
    let action = match request.uri().query() {
        Some(query) if query.split('&').any(|part| part == "service=git-receive-pack") => GitAction::Write,
        _ => GitAction::Read,
    };

    handle_git_http(state, owner, name, action, request).await
}

async fn upload_pack(
    State(state): State<Arc<AppState>>,
    Path((owner, name)): Path<(String, String)>,
    request: Request,
) -> Response {
    handle_git_http(state, owner, name, GitAction::Read, request).await
}

async fn receive_pack(
    State(state): State<Arc<AppState>>,
    Path((owner, name)): Path<(String, String)>,
    request: Request,
) -> Response {
    handle_git_http(state, owner, name, GitAction::Write, request).await
}

async fn handle_git_http(
    state: Arc<AppState>,
    owner: String,
    name: String,
    action: GitAction,
    request: Request,
) -> Response {
    let repo_name = name.trim_end_matches(".git").to_string();
    let (parts, body) = request.into_parts();

    let body_bytes = match to_bytes(body, MAX_GIT_REQUEST_BODY).await {
        Ok(bytes) => bytes,
        Err(_) => return text_response(StatusCode::PAYLOAD_TOO_LARGE, "Git request body too large"),
    };

    let auth_context = match resolve_auth_context(&state, &parts.headers).await {
        Ok(context) => context,
        Err(response) => return response,
    };

    if let Err(response) = check_repo_access(&state, &owner, &repo_name, auth_context.as_ref(), &action).await {
        return response;
    }

    run_git_http_backend(
        &state,
        &parts.method,
        &parts.uri,
        &parts.headers,
        &body_bytes,
        auth_context.as_ref(),
    )
    .await
}

async fn resolve_auth_context(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<Option<AccessContext>, Response> {
    let Some(raw_auth) = headers.get(header::AUTHORIZATION) else {
        return Ok(None);
    };

    let Ok(raw_auth) = raw_auth.to_str() else {
        return Err(auth_challenge_response("Invalid authorization header"));
    };

    if let Some(token) = raw_auth.strip_prefix("Bearer ") {
        let claims = auth::verify_token(&state.jwt_secret, token)
            .map_err(|_| auth_challenge_response("Invalid token"))?;
        return Ok(Some(AccessContext {
            user_id: claims.sub,
            username: claims.username,
            is_admin: claims.is_admin,
        }));
    }

    if let Some(encoded) = raw_auth.strip_prefix("Basic ") {
        return authenticate_basic(state, encoded).await;
    }

    Err(auth_challenge_response("Unsupported authorization scheme"))
}

async fn authenticate_basic(
    state: &AppState,
    encoded: &str,
) -> Result<Option<AccessContext>, Response> {
    let decoded = general_purpose::STANDARD
        .decode(encoded)
        .map_err(|_| auth_challenge_response("Invalid basic auth encoding"))?;

    let decoded = String::from_utf8(decoded)
        .map_err(|_| auth_challenge_response("Invalid basic auth payload"))?;

    let Some((username, password)) = decoded.split_once(':') else {
        return Err(auth_challenge_response("Invalid basic auth payload"));
    };

    let db = state.db.lock().await;
    let result = db.query_row(
        "SELECT id, username, password_hash, is_admin, is_active FROM users WHERE username = ?1",
        rusqlite::params![username],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, bool>(3)?,
                row.get::<_, bool>(4)?,
            ))
        },
    );

    let (user_id, username, password_hash, is_admin, is_active) = match result {
        Ok(row) => row,
        Err(_) => return Err(auth_challenge_response("Invalid credentials")),
    };

    if !is_active {
        return Err(text_response(StatusCode::FORBIDDEN, "Account is disabled"));
    }

    let verified = bcrypt::verify(password, &password_hash)
        .map_err(|_| text_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to verify credentials"))?;

    if !verified {
        return Err(auth_challenge_response("Invalid credentials"));
    }

    Ok(Some(AccessContext {
        user_id,
        username,
        is_admin,
    }))
}

async fn check_repo_access(
    state: &AppState,
    owner: &str,
    name: &str,
    auth_context: Option<&AccessContext>,
    action: &GitAction,
) -> Result<(), Response> {
    let db = state.db.lock().await;
    let result = db.query_row(
        "SELECT r.is_private, r.owner_id FROM repositories r JOIN users u ON r.owner_id = u.id WHERE u.username = ?1 AND r.name = ?2",
        rusqlite::params![owner, name],
        |row| Ok((row.get::<_, bool>(0)?, row.get::<_, String>(1)?)),
    );

    let (is_private, owner_id) = match result {
        Ok(values) => values,
        Err(_) => return Err(text_response(StatusCode::NOT_FOUND, "Repository not found")),
    };

    match action {
        GitAction::Read => {
            if !is_private {
                return Ok(());
            }

            match auth_context {
                Some(context) if context.user_id == owner_id || context.is_admin => Ok(()),
                Some(_) => Err(text_response(StatusCode::FORBIDDEN, "Access denied")),
                None => Err(auth_challenge_response("Authentication required")),
            }
        }
        GitAction::Write => match auth_context {
            Some(context) if context.user_id == owner_id || context.is_admin => Ok(()),
            Some(_) => Err(text_response(StatusCode::FORBIDDEN, "Access denied")),
            None => Err(auth_challenge_response("Authentication required")),
        },
    }
}

async fn run_git_http_backend(
    state: &AppState,
    method: &Method,
    uri: &Uri,
    headers: &HeaderMap,
    body: &[u8],
    auth_context: Option<&AccessContext>,
) -> Response {
    let mut command = Command::new("git");
    command.arg("http-backend");
    command.env("GIT_PROJECT_ROOT", &state.repo_base_path);
    command.env("GIT_HTTP_EXPORT_ALL", "1");
    command.env("REQUEST_METHOD", method.as_str());
    command.env("PATH_INFO", uri.path());
    command.env("QUERY_STRING", uri.query().unwrap_or(""));
    command.env("CONTENT_LENGTH", body.len().to_string());

    if let Some(content_type) = headers.get(header::CONTENT_TYPE).and_then(|v| v.to_str().ok()) {
        command.env("CONTENT_TYPE", content_type);
    }

    if let Some(protocol) = headers.get("git-protocol").and_then(|v| v.to_str().ok()) {
        command.env("HTTP_GIT_PROTOCOL", protocol);
    }

    if let Some(context) = auth_context {
        command.env("REMOTE_USER", &context.username);
    }

    command.stdin(std::process::Stdio::piped());
    command.stdout(std::process::Stdio::piped());
    command.stderr(std::process::Stdio::piped());

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(_) => return text_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to start git http-backend"),
    };

    if let Some(mut stdin) = child.stdin.take() {
        if stdin.write_all(body).await.is_err() {
            return text_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to write request to git http-backend");
        }
    }

    let output = match child.wait_with_output().await {
        Ok(output) => output,
        Err(_) => return text_response(StatusCode::INTERNAL_SERVER_ERROR, "Failed to run git http-backend"),
    };

    if !output.status.success() && output.stdout.is_empty() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let message = if stderr.trim().is_empty() {
            "git http-backend failed".to_string()
        } else {
            stderr.trim().to_string()
        };
        return text_response(StatusCode::INTERNAL_SERVER_ERROR, &message);
    }

    match parse_cgi_response(&output.stdout) {
        Ok(response) => response,
        Err(_) => text_response(StatusCode::INTERNAL_SERVER_ERROR, "Invalid response from git http-backend"),
    }
}

fn parse_cgi_response(stdout: &[u8]) -> Result<Response, ()> {
    let (header_bytes, body_bytes) = split_cgi_response(stdout).ok_or(())?;
    let header_text = std::str::from_utf8(header_bytes).map_err(|_| ())?;

    let mut status = StatusCode::OK;
    let mut builder = Response::builder();

    for line in header_text.lines() {
        let line = line.trim_end_matches('\r');
        if line.is_empty() {
            continue;
        }

        if let Some(value) = line.strip_prefix("Status:") {
            let value = value.trim();
            let code = value
                .split_whitespace()
                .next()
                .ok_or(())?
                .parse::<u16>()
                .map_err(|_| ())?;
            status = StatusCode::from_u16(code).map_err(|_| ())?;
            continue;
        }

        let Some((name, value)) = line.split_once(':') else {
            continue;
        };

        let header_name = HeaderName::from_bytes(name.trim().as_bytes()).map_err(|_| ())?;
        let header_value = HeaderValue::from_str(value.trim()).map_err(|_| ())?;
        builder = builder.header(header_name, header_value);
    }

    builder
        .status(status)
        .body(Body::from(body_bytes.to_vec()))
        .map_err(|_| ())
}

fn split_cgi_response(stdout: &[u8]) -> Option<(&[u8], &[u8])> {
    if let Some(index) = stdout.windows(4).position(|window| window == b"\r\n\r\n") {
        let body_start = index + 4;
        return Some((&stdout[..index], &stdout[body_start..]));
    }

    if let Some(index) = stdout.windows(2).position(|window| window == b"\n\n") {
        let body_start = index + 2;
        return Some((&stdout[..index], &stdout[body_start..]));
    }

    None
}

fn text_response(status: StatusCode, message: &str) -> Response {
    (status, message.to_string()).into_response()
}

fn auth_challenge_response(message: &str) -> Response {
    Response::builder()
        .status(StatusCode::UNAUTHORIZED)
        .header(header::WWW_AUTHENTICATE, r#"Basic realm="GitRust""#)
        .body(Body::from(message.to_string()))
        .unwrap_or_else(|_| text_response(StatusCode::UNAUTHORIZED, message))
}
