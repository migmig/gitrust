use axum::{
    extract::{Path, State},
    routing::{get, put, delete},
    Json, Router,
    http::{StatusCode, HeaderMap},
};
use std::sync::Arc;
use crate::{AppState, auth, models::*};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/stats", get(get_stats))
        .route("/users", get(list_users))
        .route("/users/:id", put(update_user).delete(delete_user))
        .route("/repos", get(list_all_repos))
        .route("/repos/:id", delete(delete_repo_admin))
}

fn require_admin(state: &AppState, headers: &HeaderMap) -> Result<auth::Claims, (StatusCode, Json<ApiResponse<()>>)> {
    let token = auth::extract_token_from_header(headers)
        .ok_or((StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Authentication required"))))?;
    let claims = auth::verify_token(&state.jwt_secret, &token)
        .map_err(|_| (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Invalid token"))))?;
    if !claims.is_admin {
        return Err((StatusCode::FORBIDDEN, Json(ApiResponse::error("Admin access required"))));
    }
    Ok(claims)
}

async fn get_stats(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> (StatusCode, Json<ApiResponse<StatsResponse>>) {
    if let Err((status, resp)) = require_admin(&state, &headers) {
        return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
    }

    let db = state.db.lock().await;

    let total_users: i64 = db.query_row("SELECT COUNT(*) FROM users", [], |r| r.get(0)).unwrap_or(0);
    let total_repos: i64 = db.query_row("SELECT COUNT(*) FROM repositories", [], |r| r.get(0)).unwrap_or(0);
    let active_users: i64 = db.query_row("SELECT COUNT(*) FROM users WHERE is_active = 1", [], |r| r.get(0)).unwrap_or(0);

    (StatusCode::OK, Json(ApiResponse::ok(StatsResponse {
        total_users,
        total_repos,
        active_users,
    })))
}

async fn list_users(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> (StatusCode, Json<ApiResponse<Vec<User>>>) {
    if let Err((status, resp)) = require_admin(&state, &headers) {
        return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
    }

    let db = state.db.lock().await;
    let mut stmt = db.prepare(
        "SELECT id, username, email, is_admin, is_active, created_at FROM users ORDER BY created_at DESC"
    ).unwrap();

    let users: Vec<User> = stmt.query_map([], |row| {
        Ok(User {
            id: row.get(0)?,
            username: row.get(1)?,
            email: row.get(2)?,
            is_admin: row.get(3)?,
            is_active: row.get(4)?,
            created_at: row.get(5)?,
        })
    }).unwrap().filter_map(|r| r.ok()).collect();

    (StatusCode::OK, Json(ApiResponse::ok(users)))
}

async fn update_user(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(user_id): Path<String>,
    Json(body): Json<UpdateUserRequest>,
) -> (StatusCode, Json<ApiResponse<String>>) {
    let claims = match require_admin(&state, &headers) {
        Ok(c) => c,
        Err((status, resp)) => return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error")))),
    };

    if claims.sub == user_id {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Cannot modify your own admin status")));
    }

    let db = state.db.lock().await;

    let mut updates = vec![];
    let mut params: Vec<Box<dyn rusqlite::types::ToSql>> = vec![];

    if let Some(is_admin) = body.is_admin {
        updates.push("is_admin = ?");
        params.push(Box::new(is_admin as i32));
    }
    if let Some(is_active) = body.is_active {
        updates.push("is_active = ?");
        params.push(Box::new(is_active as i32));
    }

    if updates.is_empty() {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("No updates provided")));
    }

    let query = format!("UPDATE users SET {} WHERE id = ?", updates.join(", "));
    params.push(Box::new(user_id.clone()));

    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();

    match db.execute(&query, param_refs.as_slice()) {
        Ok(0) => (StatusCode::NOT_FOUND, Json(ApiResponse::error("User not found"))),
        Ok(_) => (StatusCode::OK, Json(ApiResponse::ok("User updated".to_string()))),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&format!("Error: {}", e)))),
    }
}

async fn delete_user(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(user_id): Path<String>,
) -> (StatusCode, Json<ApiResponse<String>>) {
    let claims = match require_admin(&state, &headers) {
        Ok(c) => c,
        Err((status, resp)) => return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error")))),
    };

    if claims.sub == user_id {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Cannot delete yourself")));
    }

    let db = state.db.lock().await;

    // Get user's repos for cleanup
    let username: Option<String> = db.query_row(
        "SELECT username FROM users WHERE id = ?1",
        rusqlite::params![user_id],
        |row| row.get(0),
    ).ok();

    if let Some(ref uname) = username {
        let repo_dir = format!("{}/{}", state.repo_base_path, uname);
        let _ = std::fs::remove_dir_all(&repo_dir);
    }

    db.execute("DELETE FROM repositories WHERE owner_id = ?1", rusqlite::params![user_id]).unwrap();
    match db.execute("DELETE FROM users WHERE id = ?1", rusqlite::params![user_id]) {
        Ok(0) => (StatusCode::NOT_FOUND, Json(ApiResponse::error("User not found"))),
        Ok(_) => (StatusCode::OK, Json(ApiResponse::ok("User deleted".to_string()))),
        Err(e) => (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&format!("Error: {}", e)))),
    }
}

async fn list_all_repos(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> (StatusCode, Json<ApiResponse<Vec<Repository>>>) {
    if let Err((status, resp)) = require_admin(&state, &headers) {
        return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
    }

    let db = state.db.lock().await;
    let mut stmt = db.prepare(
        "SELECT r.id, r.name, r.description, r.owner_id, u.username, r.is_private, r.created_at, r.updated_at \
         FROM repositories r JOIN users u ON r.owner_id = u.id ORDER BY r.updated_at DESC"
    ).unwrap();

    let repos: Vec<Repository> = stmt.query_map([], |row| {
        Ok(Repository {
            id: row.get(0)?,
            name: row.get(1)?,
            description: row.get(2)?,
            owner_id: row.get(3)?,
            owner_name: row.get(4)?,
            is_private: row.get(5)?,
            created_at: row.get(6)?,
            updated_at: row.get(7)?,
        })
    }).unwrap().filter_map(|r| r.ok()).collect();

    (StatusCode::OK, Json(ApiResponse::ok(repos)))
}

async fn delete_repo_admin(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(repo_id): Path<String>,
) -> (StatusCode, Json<ApiResponse<String>>) {
    if let Err((status, resp)) = require_admin(&state, &headers) {
        return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
    }

    let db = state.db.lock().await;

    let result = db.query_row(
        "SELECT r.name, u.username FROM repositories r JOIN users u ON r.owner_id = u.id WHERE r.id = ?1",
        rusqlite::params![repo_id],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    );

    match result {
        Ok((name, owner)) => {
            let repo_path = format!("{}/{}/{}.git", state.repo_base_path, owner, name);
            let _ = std::fs::remove_dir_all(&repo_path);
            db.execute("DELETE FROM repositories WHERE id = ?1", rusqlite::params![repo_id]).unwrap();
            (StatusCode::OK, Json(ApiResponse::ok("Repository deleted".to_string())))
        }
        Err(_) => (StatusCode::NOT_FOUND, Json(ApiResponse::error("Repository not found"))),
    }
}
