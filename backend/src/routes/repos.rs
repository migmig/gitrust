use axum::{
    extract::{Path, State},
    routing::get,
    Json, Router,
    http::{StatusCode, HeaderMap},
};
use std::sync::Arc;
use crate::{AppState, auth, models::*};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/", get(list_repos).post(create_repo))
        .route("/:owner", get(get_owner_page))
        .route("/:owner/:name", get(get_repo).delete(delete_repo))
}

async fn list_repos(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> (StatusCode, Json<ApiResponse<Vec<Repository>>>) {
    let claims = auth::extract_token_from_header(&headers)
        .and_then(|t| auth::verify_token(&state.jwt_secret, &t).ok());

    let db = state.db.lock().await;

    let query = if let Some(ref c) = claims {
        format!(
            "SELECT r.id, r.name, r.description, r.owner_id, u.username, r.is_private, r.created_at, r.updated_at \
             FROM repositories r JOIN users u ON r.owner_id = u.id \
             WHERE r.is_private = 0 OR r.owner_id = '{}' \
             ORDER BY r.updated_at DESC",
            c.sub
        )
    } else {
        "SELECT r.id, r.name, r.description, r.owner_id, u.username, r.is_private, r.created_at, r.updated_at \
         FROM repositories r JOIN users u ON r.owner_id = u.id \
         WHERE r.is_private = 0 \
         ORDER BY r.updated_at DESC".to_string()
    };

    let mut stmt = db.prepare(&query).unwrap();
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

async fn create_repo(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(body): Json<CreateRepoRequest>,
) -> (StatusCode, Json<ApiResponse<Repository>>) {
    let token = match auth::extract_token_from_header(&headers) {
        Some(t) => t,
        None => return (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Authentication required"))),
    };
    let claims = match auth::verify_token(&state.jwt_secret, &token) {
        Ok(c) => c,
        Err(_) => return (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Invalid token"))),
    };

    // Validate repo name
    if body.name.is_empty() || body.name.len() > 100 {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Repository name must be 1-100 characters")));
    }
    if !body.name.chars().all(|c| c.is_alphanumeric() || c == '-' || c == '_' || c == '.') {
        return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Repository name can only contain alphanumeric, -, _, .")));
    }

    let repo_id = uuid::Uuid::new_v4().to_string();
    let description = body.description.unwrap_or_default();
    let is_private = body.is_private.unwrap_or(false);
    let now = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S").to_string();

    // Initialize bare git repository
    let repo_path = format!("{}/{}/{}.git", state.repo_base_path, claims.username, body.name);
    if let Err(e) = std::fs::create_dir_all(&repo_path) {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&format!("Failed to create directory: {}", e))));
    }

    if let Err(e) = git2::Repository::init_bare(&repo_path) {
        return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&format!("Failed to init git repo: {}", e))));
    }

    // Create initial commit with README
    {
        let git_repo = git2::Repository::open(&repo_path).unwrap();
        let sig = git2::Signature::now(&claims.username, &format!("{}@gitrust.local", claims.username)).unwrap();

        let readme_content = format!("# {}\n\n{}\n", body.name, description);
        let blob_oid = git_repo.blob(readme_content.as_bytes()).unwrap();

        let mut tree_builder = git_repo.treebuilder(None).unwrap();
        tree_builder.insert("README.md", blob_oid, 0o100644).unwrap();
        let tree_oid = tree_builder.write().unwrap();
        let tree = git_repo.find_tree(tree_oid).unwrap();

        git_repo.commit(
            Some("refs/heads/main"),
            &sig,
            &sig,
            "Initial commit",
            &tree,
            &[],
        ).unwrap();

        // Set HEAD to main
        git_repo.set_head("refs/heads/main").unwrap();
    }

    let db = state.db.lock().await;
    let result = db.execute(
        "INSERT INTO repositories (id, name, description, owner_id, is_private, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        rusqlite::params![repo_id, body.name, description, claims.sub, is_private as i32, now, now],
    );

    match result {
        Ok(_) => {
            let repo = Repository {
                id: repo_id,
                name: body.name,
                description,
                owner_id: claims.sub.clone(),
                owner_name: Some(claims.username),
                is_private,
                created_at: now.clone(),
                updated_at: now,
            };
            (StatusCode::CREATED, Json(ApiResponse::ok(repo)))
        }
        Err(e) => {
            if e.to_string().contains("UNIQUE") {
                (StatusCode::CONFLICT, Json(ApiResponse::error("Repository already exists")))
            } else {
                (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&format!("Database error: {}", e))))
            }
        }
    }
}

async fn get_repo(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((owner, name)): Path<(String, String)>,
) -> (StatusCode, Json<ApiResponse<Repository>>) {
    let claims = auth::extract_token_from_header(&headers)
        .and_then(|t| auth::verify_token(&state.jwt_secret, &t).ok());

    let db = state.db.lock().await;
    let result = db.query_row(
        "SELECT r.id, r.name, r.description, r.owner_id, u.username, r.is_private, r.created_at, r.updated_at \
         FROM repositories r JOIN users u ON r.owner_id = u.id \
         WHERE u.username = ?1 AND r.name = ?2",
        rusqlite::params![owner, name],
        |row| {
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
        },
    );

    match result {
        Ok(repo) => {
            if repo.is_private {
                if let Some(ref c) = claims {
                    if c.sub != repo.owner_id && !c.is_admin {
                        return (StatusCode::FORBIDDEN, Json(ApiResponse::error("Access denied")));
                    }
                } else {
                    return (StatusCode::FORBIDDEN, Json(ApiResponse::error("Access denied")));
                }
            }
            (StatusCode::OK, Json(ApiResponse::ok(repo)))
        }
        Err(_) => (StatusCode::NOT_FOUND, Json(ApiResponse::error("Repository not found"))),
    }
}

async fn get_owner_page(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(owner): Path<String>,
) -> (StatusCode, Json<ApiResponse<OwnerPageData>>) {
    let claims = auth::extract_token_from_header(&headers)
        .and_then(|t| auth::verify_token(&state.jwt_secret, &t).ok());

    let db = state.db.lock().await;

    let user = match db.query_row(
        "SELECT id, username, email, is_admin, is_active, created_at FROM users WHERE username = ?1",
        rusqlite::params![owner],
        |row| {
            Ok(PublicUser {
                id: row.get(0)?,
                username: row.get(1)?,
                is_admin: row.get(3)?,
                is_active: row.get(4)?,
                created_at: row.get(5)?,
            })
        },
    ) {
        Ok(user) => user,
        Err(_) => return (StatusCode::NOT_FOUND, Json(ApiResponse::error("User not found"))),
    };

    let can_view_private = claims
        .as_ref()
        .map(|c| c.sub == user.id || c.is_admin)
        .unwrap_or(false);

    let query = if can_view_private {
        "SELECT r.id, r.name, r.description, r.owner_id, u.username, r.is_private, r.created_at, r.updated_at \
         FROM repositories r JOIN users u ON r.owner_id = u.id \
         WHERE u.username = ?1 \
         ORDER BY r.updated_at DESC"
    } else {
        "SELECT r.id, r.name, r.description, r.owner_id, u.username, r.is_private, r.created_at, r.updated_at \
         FROM repositories r JOIN users u ON r.owner_id = u.id \
         WHERE u.username = ?1 AND r.is_private = 0 \
         ORDER BY r.updated_at DESC"
    };

    let mut stmt = match db.prepare(query) {
        Ok(stmt) => stmt,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&format!("Database error: {}", e)))),
    };

    let repositories: Vec<Repository> = match stmt.query_map(rusqlite::params![owner], |row| {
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
    }) {
        Ok(rows) => rows.filter_map(|row| row.ok()).collect(),
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&format!("Database error: {}", e)))),
    };

    (
        StatusCode::OK,
        Json(ApiResponse::ok(OwnerPageData {
            user,
            repositories,
        })),
    )
}

async fn delete_repo(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((owner, name)): Path<(String, String)>,
) -> (StatusCode, Json<ApiResponse<String>>) {
    let token = match auth::extract_token_from_header(&headers) {
        Some(t) => t,
        None => return (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Authentication required"))),
    };
    let claims = match auth::verify_token(&state.jwt_secret, &token) {
        Ok(c) => c,
        Err(_) => return (StatusCode::UNAUTHORIZED, Json(ApiResponse::error("Invalid token"))),
    };

    let db = state.db.lock().await;

    // Check ownership or admin
    let result = db.query_row(
        "SELECT r.id, r.owner_id FROM repositories r JOIN users u ON r.owner_id = u.id WHERE u.username = ?1 AND r.name = ?2",
        rusqlite::params![owner, name],
        |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
    );

    match result {
        Ok((repo_id, owner_id)) => {
            if claims.sub != owner_id && !claims.is_admin {
                return (StatusCode::FORBIDDEN, Json(ApiResponse::error("Access denied")));
            }

            // Delete from filesystem
            let repo_path = format!("{}/{}/{}.git", state.repo_base_path, owner, name);
            let _ = std::fs::remove_dir_all(&repo_path);

            db.execute("DELETE FROM repositories WHERE id = ?1", rusqlite::params![repo_id]).unwrap();
            (StatusCode::OK, Json(ApiResponse::ok("Repository deleted".to_string())))
        }
        Err(_) => (StatusCode::NOT_FOUND, Json(ApiResponse::error("Repository not found"))),
    }
}
