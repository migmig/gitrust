mod db;
mod auth;
mod routes;
mod models;

use axum::Router;
use std::sync::Arc;
use tokio::sync::Mutex;
use tower_http::cors::{CorsLayer, Any};
use tower_http::services::{ServeDir, ServeFile};
use std::net::SocketAddr;

pub struct AppState {
    pub db: Mutex<rusqlite::Connection>,
    pub jwt_secret: String,
    pub repo_base_path: String,
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let db_path = std::env::var("GITRUST_DB_PATH").unwrap_or_else(|_| "gitrust.db".to_string());
    let jwt_secret = std::env::var("GITRUST_JWT_SECRET").unwrap_or_else(|_| "gitrust-secret-key-change-in-production".to_string());
    let repo_base_path = std::env::var("GITRUST_REPO_PATH").unwrap_or_else(|_| "./repositories".to_string());
    let port: u16 = std::env::var("GITRUST_PORT").unwrap_or_else(|_| "3001".to_string()).parse().unwrap_or(3001);

    // Ensure repo directory exists
    std::fs::create_dir_all(&repo_base_path).expect("Failed to create repository directory");

    let conn = rusqlite::Connection::open(&db_path).expect("Failed to open database");
    db::initialize_db(&conn).expect("Failed to initialize database");

    let state = Arc::new(AppState {
        db: Mutex::new(conn),
        jwt_secret,
        repo_base_path,
    });

    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    let api_routes = Router::new()
        .nest("/auth", routes::auth::router())
        .nest("/repos", routes::repos::router())
        .nest("/admin", routes::admin::router())
        .nest("/git", routes::git::router());

    let app = Router::new()
        .merge(routes::git_http::router())
        .nest("/api", api_routes)
        .nest_service("/assets", ServeDir::new("../frontend/dist/assets"))
        .route_service("/favicon.svg", ServeFile::new("../frontend/dist/favicon.svg"))
        .route_service("/icons.svg", ServeFile::new("../frontend/dist/icons.svg"))
        .route_service("/", ServeFile::new("../frontend/dist/index.html"))
        .route_service("/login", ServeFile::new("../frontend/dist/index.html"))
        .route_service("/new", ServeFile::new("../frontend/dist/index.html"))
        .route_service("/admin", ServeFile::new("../frontend/dist/index.html"))
        .route_service("/:owner", ServeFile::new("../frontend/dist/index.html"))
        .route_service("/:owner/:name", ServeFile::new("../frontend/dist/index.html"))
        .route_service("/:owner/:name/*path", ServeFile::new("../frontend/dist/index.html"))
        .fallback_service(ServeFile::new("../frontend/dist/index.html"))
        .with_state(state.clone())
        .layer(cors);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    tracing::info!("GitRust server listening on {}", addr);
    println!("🚀 GitRust server running at http://localhost:{}", port);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
