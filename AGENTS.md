# PROJECT KNOWLEDGE BASE

**Generated:** 2026-04-10 Asia/Seoul
**Git:** repo root is not a git repository

## OVERVIEW
GitRust is a small full-stack Git hosting app: Rust/Axum backend, Vite/React frontend, SQLite storage, local bare repositories on disk.

## STRUCTURE
```text
gitrust/
├── backend/              # Rust API server; also serves built frontend assets
│   └── src/routes/       # auth, repos, git, admin HTTP slices
├── frontend/             # React UI and Vite toolchain
│   └── src/pages/        # route-level screens and most user-facing flows
└── README.md             # product + runbook overview
```

## WHERE TO LOOK
| Task | Location | Notes |
|---|---|---|
| Run/build app | `README.md`, `frontend/package.json`, `backend/Cargo.toml` | No Makefile/Justfile/CI found |
| Backend startup/config | `backend/src/main.rs` | Reads env vars, mounts `/api`, serves `../frontend/dist` |
| API contract | `backend/src/models.rs`, `frontend/src/api/client.ts` | Shared shape is `success/data/message` |
| Auth flow | `backend/src/routes/auth.rs`, `backend/src/auth.rs`, `frontend/src/hooks/useAuth.ts` | JWT in `localStorage`, Bearer on requests |
| Repo CRUD | `backend/src/routes/repos.rs`, `frontend/src/pages/DashboardPage.tsx`, `NewRepoPage.tsx` | Bare repo creation plus initial README commit |
| Git browser | `backend/src/routes/git.rs`, `frontend/src/pages/RepoPage.tsx` | Tree/blob/commit/branch flow |
| Admin tools | `backend/src/routes/admin.rs`, `frontend/src/pages/AdminPage.tsx` | Admin-only endpoints and UI |
| Shared UI shell | `frontend/src/App.tsx`, `frontend/src/components/Header.tsx`, `frontend/src/index.css` | Route gating and global styles |

## CODE MAP
| Symbol / Module | Location | Role |
|---|---|---|
| `AppState` | `backend/src/main.rs` | Shared DB/JWT/repo-path state for all backend routes |
| `routes::{auth,repos,git,admin}` | `backend/src/routes/` | Backend HTTP domains |
| `ApiResponse<T>` | `backend/src/models.rs` | Uniform backend response envelope |
| `api` | `frontend/src/api/client.ts` | Frontend endpoint wrapper for all backend calls |
| `useAuth` | `frontend/src/hooks/useAuth.ts` | User bootstrap, login/register/logout, token storage |
| `App` | `frontend/src/App.tsx` | Top-level route map and auth gating |

## CONVENTIONS
- Root is a coordination layer, not a build workspace. Backend and frontend keep separate tooling.
- Backend serves the built frontend via `ServeDir("../frontend/dist")`; production/local run flow assumes frontend build artifacts exist.
- API shape is intentionally uniform: backend returns `success`, `data`, `message`; frontend expects that wrapper everywhere.
- JWT auth is lightweight and client-driven: token in `localStorage`, header injection in `frontend/src/api/client.ts`, user bootstrap through `/api/auth/me`.
- New repositories are created as bare repos on disk and receive an initial `README.md` commit on `main`.

## ANTI-PATTERNS (THIS PROJECT)
- Do not document this repo as a Cargo workspace or a single git repo; root is neither.
- Do not assume CI, test runners, or task runners exist. None were found.
- Do not bypass the shared API envelope on either side without updating both backend models and frontend client handling.
- Do not treat admin, git, repos, and auth as one undifferentiated backend module; they are separate route slices.

## UNIQUE STYLES
- UI is intentionally simple and mostly page-local; there is no global client state library.
- Route protection is inline in `App.tsx` using `<Navigate />`, not a separate route-guard abstraction.
- Backend uses one mutex-protected SQLite connection in app state instead of a pool.

## COMMANDS
```bash
# frontend
cd frontend && npm install
cd frontend && npm run dev
cd frontend && npm run build
cd frontend && npm run lint

# backend
cd backend && cargo build --release
cd backend && GITRUST_PORT=3001 GITRUST_DB_PATH=gitrust.db GITRUST_REPO_PATH=./repositories GITRUST_JWT_SECRET=change-me ./target/release/gitrust-backend
```

## NOTES
- LSP/rust-analyzer was unavailable in this environment, so this map is based on direct file reads and code search.
- `frontend/README.md` is Vite template boilerplate, not authoritative project guidance.
- `backend/.git/hooks/*` contains stock sample hooks; do not mistake them for active project policy.

## CHILD DOCS
- `backend/AGENTS.md`
- `backend/src/routes/AGENTS.md`
- `frontend/AGENTS.md`
- `frontend/src/pages/AGENTS.md`
