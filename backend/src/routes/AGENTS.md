# BACKEND ROUTES KNOWLEDGE BASE

## OVERVIEW
HTTP route slices grouped by product domain: auth, repos, git, admin.

## WHERE TO LOOK
| Slice | File | Notes |
|---|---|---|
| Auth | `auth.rs` | register, login, me |
| Repositories | `repos.rs` | list/create/get/delete repo plus filesystem init |
| Git browser | `git.rs` | commits, tree, blob, branches |
| Admin | `admin.rs` | stats, user management, global repo management |
| Route exports | `mod.rs` | Re-exports the four slices |

## CONVENTIONS
- Every route module returns `(StatusCode, Json<ApiResponse<_>>)`.
- Auth checks are explicit: extract Bearer token, verify claims, then branch on owner/admin rights.
- Public/private repository rules are enforced in route code, especially in `repos.rs` and `git.rs`.
- Admin authorization uses a local `require_admin` helper inside `admin.rs`.
- Route modules depend on shared `AppState`, `auth`, and `models`; they do not define separate service structs.

## DOMAIN NOTES
- `auth.rs`: first registered user is auto-admin; `/me` rehydrates current user from token.
- `repos.rs`: creating a repo also creates a bare git repo and writes an initial `README.md` commit on `main`.
- `git.rs`: repo access check happens before filesystem Git operations; branch defaults to `main`.
- `admin.rs`: admins can toggle admin/active status, delete users, and delete any repository.

## ANTI-PATTERNS
- Do not add route handlers that skip the shared `ApiResponse` shape.
- Do not assume repo access means filesystem access only; DB visibility rules matter first.
- Do not duplicate auth logic inconsistently across slices; follow existing token/claims patterns.
- Do not move cross-slice models into route files unless the contract is truly local.

## EXTENDING
- New route slice: export it from `mod.rs`, nest it from `main.rs`, and align frontend `api/client.ts` naming with backend path groups.
- New protected endpoint: mirror existing auth extraction and owner/admin checks instead of inventing a new pattern.
