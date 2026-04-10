use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
    http::{StatusCode, HeaderMap},
};
use std::sync::Arc;
use crate::{AppState, auth, models::*};

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/:owner/:name/commits", get(list_commits))
        .route("/:owner/:name/commits/:oid", get(get_commit))
        .route("/:owner/:name/tree", get(list_tree))
        .route("/:owner/:name/tree/*path", get(list_tree_path))
        .route("/:owner/:name/blob/*path", get(get_blob))
        .route("/:owner/:name/branches", get(list_branches))
}

fn open_repo(state: &AppState, owner: &str, name: &str) -> Result<git2::Repository, String> {
    let repo_path = format!("{}/{}/{}.git", state.repo_base_path, owner, name);
    git2::Repository::open(&repo_path).map_err(|e| format!("Failed to open repository: {}", e))
}

fn check_repo_access(
    _state: &AppState,
    db: &rusqlite::Connection,
    owner: &str,
    name: &str,
    claims: &Option<auth::Claims>,
) -> Result<(), (StatusCode, Json<ApiResponse<()>>)> {
    let result = db.query_row(
        "SELECT r.is_private, r.owner_id FROM repositories r JOIN users u ON r.owner_id = u.id WHERE u.username = ?1 AND r.name = ?2",
        rusqlite::params![owner, name],
        |row| Ok((row.get::<_, bool>(0)?, row.get::<_, String>(1)?)),
    );

    match result {
        Ok((is_private, owner_id)) => {
            if is_private {
                match claims {
                    Some(c) if c.sub == owner_id || c.is_admin => Ok(()),
                    _ => Err((StatusCode::FORBIDDEN, Json(ApiResponse::error("Access denied")))),
                }
            } else {
                Ok(())
            }
        }
        Err(_) => Err((StatusCode::NOT_FOUND, Json(ApiResponse::error("Repository not found")))),
    }
}

#[derive(serde::Deserialize)]
pub struct CommitQuery {
    pub page: Option<u32>,
    pub per_page: Option<u32>,
    pub branch: Option<String>,
}

async fn list_commits(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<CommitQuery>,
) -> (StatusCode, Json<ApiResponse<Vec<CommitInfo>>>) {
    let claims = auth::extract_token_from_header(&headers)
        .and_then(|t| auth::verify_token(&state.jwt_secret, &t).ok());

    {
        let db = state.db.lock().await;
        if let Err((status, resp)) = check_repo_access(&state, &db, &owner, &name, &claims) {
            return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
        }
    }

    let repo = match open_repo(&state, &owner, &name) {
        Ok(r) => r,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&e))),
    };

    let branch = query.branch.unwrap_or_else(|| "main".to_string());
    let page = query.page.unwrap_or(1).max(1);
    let per_page = query.per_page.unwrap_or(20).min(100);
    let skip = ((page - 1) * per_page) as usize;

    let reference = match repo.find_reference(&format!("refs/heads/{}", branch)) {
        Ok(r) => r,
        Err(_) => return (StatusCode::OK, Json(ApiResponse::ok(vec![]))),
    };

    let oid = reference.target().unwrap();
    let mut revwalk = repo.revwalk().unwrap();
    revwalk.push(oid).unwrap();
    revwalk.set_sorting(git2::Sort::TIME).unwrap();

    let commits: Vec<CommitInfo> = revwalk
        .skip(skip)
        .take(per_page as usize)
        .filter_map(|oid| {
            let oid = oid.ok()?;
            let commit = repo.find_commit(oid).ok()?;
            let time = commit.time();
            let datetime = chrono::DateTime::from_timestamp(time.seconds(), 0)
                .unwrap_or_default();
            let author = commit.author();
            let author_name = author.name().unwrap_or("Unknown").to_string();
            let author_email = author.email().unwrap_or("").to_string();
            let message = commit.message().unwrap_or("").to_string();

            Some(CommitInfo {
                id: oid.to_string(),
                short_id: oid.to_string()[..7].to_string(),
                message,
                author_name,
                author_email,
                timestamp: time.seconds(),
                date: datetime.format("%Y-%m-%d %H:%M:%S").to_string(),
            })
        })
        .collect();

    (StatusCode::OK, Json(ApiResponse::ok(commits)))
}

async fn get_commit(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((owner, name, oid)): Path<(String, String, String)>,
) -> (StatusCode, Json<ApiResponse<CommitInfo>>) {
    let claims = auth::extract_token_from_header(&headers)
        .and_then(|t| auth::verify_token(&state.jwt_secret, &t).ok());

    {
        let db = state.db.lock().await;
        if let Err((status, resp)) = check_repo_access(&state, &db, &owner, &name, &claims) {
            return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
        }
    }

    let repo = match open_repo(&state, &owner, &name) {
        Ok(r) => r,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&e))),
    };

    let oid = match git2::Oid::from_str(&oid) {
        Ok(o) => o,
        Err(_) => return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Invalid commit ID"))),
    };

    let commit = match repo.find_commit(oid) {
        Ok(c) => c,
        Err(_) => return (StatusCode::NOT_FOUND, Json(ApiResponse::error("Commit not found"))),
    };

    let time = commit.time();
    let datetime = chrono::DateTime::from_timestamp(time.seconds(), 0).unwrap_or_default();

    let info = CommitInfo {
        id: oid.to_string(),
        short_id: oid.to_string()[..7].to_string(),
        message: commit.message().unwrap_or("").to_string(),
        author_name: commit.author().name().unwrap_or("Unknown").to_string(),
        author_email: commit.author().email().unwrap_or("").to_string(),
        timestamp: time.seconds(),
        date: datetime.format("%Y-%m-%d %H:%M:%S").to_string(),
    };

    (StatusCode::OK, Json(ApiResponse::ok(info)))
}

async fn list_tree(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((owner, name)): Path<(String, String)>,
    Query(query): Query<CommitQuery>,
) -> (StatusCode, Json<ApiResponse<Vec<TreeEntry>>>) {
    list_tree_inner(&state, &headers, &owner, &name, "", &query).await
}

async fn list_tree_path(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((owner, name, path)): Path<(String, String, String)>,
    Query(query): Query<CommitQuery>,
) -> (StatusCode, Json<ApiResponse<Vec<TreeEntry>>>) {
    list_tree_inner(&state, &headers, &owner, &name, &path, &query).await
}

async fn list_tree_inner(
    state: &AppState,
    headers: &HeaderMap,
    owner: &str,
    name: &str,
    path: &str,
    query: &CommitQuery,
) -> (StatusCode, Json<ApiResponse<Vec<TreeEntry>>>) {
    let claims = auth::extract_token_from_header(headers)
        .and_then(|t| auth::verify_token(&state.jwt_secret, &t).ok());

    {
        let db = state.db.lock().await;
        if let Err((status, resp)) = check_repo_access(state, &db, owner, name, &claims) {
            return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
        }
    }

    let repo = match open_repo(state, owner, name) {
        Ok(r) => r,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&e))),
    };

    let branch = query.branch.as_deref().unwrap_or("main");
    let reference = match repo.find_reference(&format!("refs/heads/{}", branch)) {
        Ok(r) => r,
        Err(_) => return (StatusCode::OK, Json(ApiResponse::ok(vec![]))),
    };

    let commit = repo.find_commit(reference.target().unwrap()).unwrap();
    let tree = commit.tree().unwrap();

    let target_tree = if path.is_empty() {
        tree
    } else {
        match tree.get_path(std::path::Path::new(path)) {
            Ok(entry) => {
                let obj = entry.to_object(&repo).unwrap();
                match obj.as_tree() {
                    Some(t) => t.clone(),
                    None => return (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Path is not a directory"))),
                }
            }
            Err(_) => return (StatusCode::NOT_FOUND, Json(ApiResponse::error("Path not found"))),
        }
    };

    let mut entries: Vec<TreeEntry> = target_tree.iter().map(|entry| {
        let kind = match entry.kind() {
            Some(git2::ObjectType::Blob) => "blob",
            Some(git2::ObjectType::Tree) => "tree",
            _ => "unknown",
        };
        let size = if kind == "blob" {
            entry.to_object(&repo).ok().and_then(|o| o.as_blob().map(|b| b.size() as u64))
        } else {
            None
        };
        TreeEntry {
            name: entry.name().unwrap_or("").to_string(),
            entry_type: kind.to_string(),
            id: entry.id().to_string(),
            size,
        }
    }).collect();

    // Sort: directories first, then files
    entries.sort_by(|a, b| {
        if a.entry_type == b.entry_type {
            a.name.cmp(&b.name)
        } else if a.entry_type == "tree" {
            std::cmp::Ordering::Less
        } else {
            std::cmp::Ordering::Greater
        }
    });

    (StatusCode::OK, Json(ApiResponse::ok(entries)))
}

async fn get_blob(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((owner, name, path)): Path<(String, String, String)>,
    Query(query): Query<CommitQuery>,
) -> (StatusCode, Json<ApiResponse<FileContent>>) {
    let claims = auth::extract_token_from_header(&headers)
        .and_then(|t| auth::verify_token(&state.jwt_secret, &t).ok());

    {
        let db = state.db.lock().await;
        if let Err((status, resp)) = check_repo_access(&state, &db, &owner, &name, &claims) {
            return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
        }
    }

    let repo = match open_repo(&state, &owner, &name) {
        Ok(r) => r,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&e))),
    };

    let branch = query.branch.as_deref().unwrap_or("main");
    let reference = match repo.find_reference(&format!("refs/heads/{}", branch)) {
        Ok(r) => r,
        Err(_) => return (StatusCode::NOT_FOUND, Json(ApiResponse::error("Branch not found"))),
    };

    let commit = repo.find_commit(reference.target().unwrap()).unwrap();
    let tree = commit.tree().unwrap();

    match tree.get_path(std::path::Path::new(&path)) {
        Ok(entry) => {
            let obj = entry.to_object(&repo).unwrap();
            if let Some(blob) = obj.as_blob() {
                let is_binary = blob.is_binary();
                let content = if is_binary {
                    "[Binary file]".to_string()
                } else {
                    String::from_utf8_lossy(blob.content()).to_string()
                };

                let file_name = std::path::Path::new(&path)
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();

                (StatusCode::OK, Json(ApiResponse::ok(FileContent {
                    name: file_name,
                    content,
                    size: blob.size() as u64,
                    is_binary,
                })))
            } else {
                (StatusCode::BAD_REQUEST, Json(ApiResponse::error("Path is not a file")))
            }
        }
        Err(_) => (StatusCode::NOT_FOUND, Json(ApiResponse::error("File not found"))),
    }
}

async fn list_branches(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path((owner, name)): Path<(String, String)>,
) -> (StatusCode, Json<ApiResponse<Vec<BranchInfo>>>) {
    let claims = auth::extract_token_from_header(&headers)
        .and_then(|t| auth::verify_token(&state.jwt_secret, &t).ok());

    {
        let db = state.db.lock().await;
        if let Err((status, resp)) = check_repo_access(&state, &db, &owner, &name, &claims) {
            return (status, Json(ApiResponse::error(resp.0.message.as_deref().unwrap_or("Error"))));
        }
    }

    let repo = match open_repo(&state, &owner, &name) {
        Ok(r) => r,
        Err(e) => return (StatusCode::INTERNAL_SERVER_ERROR, Json(ApiResponse::error(&e))),
    };

    let head = repo.head().ok().and_then(|h| h.shorthand().map(|s| s.to_string()));

    let branches: Vec<BranchInfo> = repo.branches(Some(git2::BranchType::Local))
        .unwrap()
        .filter_map(|b| {
            let (branch, _) = b.ok()?;
            let name = branch.name().ok()??.to_string();
            let commit_id = branch.get().target()?.to_string();
            let is_head = head.as_deref() == Some(&name);
            Some(BranchInfo { name, is_head, commit_id })
        })
        .collect();

    (StatusCode::OK, Json(ApiResponse::ok(branches)))
}
