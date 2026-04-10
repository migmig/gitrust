# BACKEND KNOWLEDGE BASE

## OVERVIEW
Rust Axum server for auth, repository management, git browsing, admin operations, SQLite state, and static frontend serving.

## STRUCTURE
```text
backend/
├── Cargo.toml
└── src/
    ├── main.rs
    ├── db.rs
    ├── auth.rs
    ├── models.rs
    └── routes/
```

## WHERE TO LOOK
| Task | Location | Notes |
|---|---|---|
| Startup/config/env vars | `src/main.rs` | Owns `AppState`, CORS, listener, frontend dist fallback |
| DB schema/bootstrap | `src/db.rs` | Inline schema creation; no migration system |
| JWT helpers | `src/auth.rs` | Claims, token encode/decode, header extraction |
| Shared DTOs | `src/models.rs` | Backend contract consumed by all routes |
| HTTP handlers | `src/routes/` | See child doc for route-level details |

## CONVENTIONS
- Shared backend state is `Arc<AppState>` with a single `Mutex<rusqlite::Connection>`.
- Tables are initialized at process startup through `initialize_db`; schema is code-first, not migration-file based.
- Response envelope is always `ApiResponse<T>`.
- Route files own request validation plus authorization checks instead of separate service layers.
- Runtime config comes from `GITRUST_*` env vars with local-dev defaults in `main.rs`.

## UNIQUE STYLES
- Repo storage is filesystem-first: bare repositories under `{repo_base_path}/{owner}/{name}.git`.
- Backend both serves API and hosts built frontend assets.
- `rusqlite` uses the `bundled` feature; local setup does not rely solely on system SQLite packaging.

## ANTI-PATTERNS
- Do not add a new endpoint without matching the existing `ApiResponse<T>` contract.
- Do not assume request auth is centralized middleware; much of it is explicit inside route handlers.
- Do not document a connection pool or async DB client here; the code uses one locked SQLite connection.
- Do not bury route-slice specifics here; keep per-domain handler details in `src/routes/AGENTS.md`.

## COMMANDS
```bash
cd backend && cargo build --release
cd backend && cargo test
cd backend && GITRUST_PORT=3001 GITRUST_DB_PATH=gitrust.db GITRUST_REPO_PATH=./repositories GITRUST_JWT_SECRET=change-me ./target/release/gitrust-backend
```

## NOTES
- `cargo test` is the standard Rust command, but no actual backend tests were found during discovery.
- Default CORS is permissive (`Any`); that is a local-dev convenience, not a production policy.
- First registered user becomes admin; remember this when seeding or reproducing auth behavior.

## CHILD DOCS
- `src/routes/AGENTS.md`
