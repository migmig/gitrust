use axum::{
    extract::State,
    routing::{get, post},
    Json, Router,
    http::{StatusCode, HeaderMap},
};
use std::sync::Arc;
use crate::{AppState, auth, models::*};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
        .route("/me", get(me))
}

async fn register(
    State(state): State<Arc<AppState>>,
    Json(body): Json<RegisterRequest>,
) -> (StatusCode, Json<ApiResponse<AuthResponse>>) {
    let normalized_username = body.username.trim().to_lowercase();
    let reserved_usernames = ["login", "new", "admin", "api", "assets", "favicon.svg", "icons.svg"];

    if body.username.len() < 2 || body.username.len() > 40 {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Username must be 2-40 characters")));
    }
    if reserved_usernames.contains(&normalized_username.as_str()) {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("This username is reserved")));
    }
    if body.password.len() < 4 {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Password must be at least 4 characters")));
    }

    let password_hash = match bcrypt::hash(&body.password, 10) {
        Ok(h) => h,
        Err(_) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error("Failed to hash password"))),
    };

    let db = state.db.lock().await;

    // Check if this is the first user (make admin)
    let user_count: i64 = db.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0)).unwrap_or(0);
    let is_admin = user_count == 0;

    let user_id = uuid::Uuid::new_v4().to_string();
    let result = db.execute(
        "INSERT INTO users (id, username, email, password_hash, is_admin) VALUES (?1, ?2, ?3, ?4, ?5)",
        rusqlite::params![user_id, body.username, body.email, password_hash, is_admin as i32],
    );

    match result {
        Ok(_) => {
            let token = auth::create_token(&state.jwt_secret, &user_id, &body.username, is_admin).unwrap();
            let user = User {
                id: user_id,
                username: body.username,
                email: body.email,
                is_admin,
                is_active: true,
                created_at: chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            };
            (StatusCode::CREATED, Json(ApiResponse::ok(AuthResponse { token, user })))
        }
        Err(e) => {
            if e.to_string().contains("UNIQUE") {
                (StatusCode::CONFLICT, Json(ApiResponse::error("Username or email already exists")))
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&format!("Database error: {}", e))))
            }
        }
    }
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(body): Json<LoginRequest>,
) -> (StatusCode, Json<ApiResponse<AuthResponse>>) {
    let db = state.db.lock().await;

    let result = db.query_row(
        "SELECT id, username, email, password_hash, is_admin, is_active, created_at FROM users WHERE username = ?1",
        rusqlite::params![body.username],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, bool>(4)?,
                row.get::<_, bool>(5)?,
                row.get::<_, String>(6)?,
            ))
        },
    );

    match result {
        Ok((id, username, email, password_hash, is_admin, is_active, created_at)) => {
            if !is_active {
                return (StatusCode::FORBIDDEN, Json(ApiResponse::error("Account is disabled")));
            }

            match bcrypt::verify(&body.password, &password_hash) {
                Ok(true) => {
                    let token = auth::create_token(&state.jwt_secret, &id, &username, is_admin).unwrap();
                    let user = User { id, username, email, is_admin, is_active, created_at };
                    (StatusCode::OK, Json(ApiResponse::ok(AuthResponse { token, user })))
                }
                _ => (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Invalid credentials"))),
            }
        }
        Err(_) => (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Invalid credentials"))),
    }
}

async fn me(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> (StatusCode, Json<ApiResponse<User>>) {
    let token = match auth::extract_token_from_header(&headers) {
        Some(t) => t,
        None => return (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("No token provided"))),
    };

    let claims = match auth::verify_token(&state.jwt_secret, &token) {
        Ok(c) => c,
        Err(_) => return (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Invalid token"))),
    };

    let db = state.db.lock().await;
    let result = db.query_row(
        "SELECT id, username, email, is_admin, is_active, created_at FROM users WHERE id = ?1",
        rusqlite::params![claims.sub],
        |row| {
            Ok(User {
                id: row.get(0)?,
                username: row.get(1)?,
                email: row.get(2)?,
                is_admin: row.get(3)?,
                is_active: row.get(4)?,
                created_at: row.get(5)?,
            })
        },
    );

    match result {
        Ok(user) => (StatusCode::OK, Json(ApiResponse::ok(user))),
        Err(_) => (StatusCode::NOT_FOUND, Json(ApiResponse::error("User not found"))),
    }
}
