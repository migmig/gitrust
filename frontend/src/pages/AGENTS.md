# FRONTEND PAGES KNOWLEDGE BASE

## OVERVIEW
Route-level screens for auth, dashboard, repository browsing, repo creation, and admin flows.

## WHERE TO LOOK
| Page | File | Notes |
|---|---|---|
| Login / Register | `LoginPage.tsx` | Form toggles between sign-in and registration |
| Dashboard | `DashboardPage.tsx` | Lists repositories |
| New repo | `NewRepoPage.tsx` | Repo creation form |
| Repository viewer | `RepoPage.tsx` | Most complex page: code/tree/blob/commits/branch switching |
| Admin | `AdminPage.tsx` | Stats, users, repos, destructive actions |

## CONVENTIONS
- Pages usually fetch their own data via `api` calls inside `useEffect` or local handlers.
- Loading state is page-local and rendered as a simple `.spinner` placeholder.
- Errors are usually stored in local component state and rendered inline.
- Route params come from `react-router-dom`; repo pages use `owner`, `name`, and wildcard path parsing.
- Destructive actions use `confirm(...)` before calling delete endpoints.

## DISTINCT PATTERNS
- `RepoPage.tsx` is the main exception to “simple page” scope: it handles tabs, breadcrumbs, tree navigation, blob viewing, commit pagination, and branch switching.
- `AdminPage.tsx` groups multiple admin datasets in one screen and reloads after each mutation.
- `LoginPage.tsx` is callback-driven; actual auth state changes happen in `useAuth`, not inside the page itself.

## ANTI-PATTERNS
- Do not push shared auth logic down into pages; keep it in `useAuth` and route gating in `App.tsx`.
- Do not add direct fetches to backend paths from page files; go through `src/api/client.ts`.
- Do not copy `RepoPage` complexity into other pages casually; it is already the heavy page and should stay isolated.

## EXTENDING
- New route screen: add page component here, wire route in `src/App.tsx`, keep data access in `api/client.ts`.
- New repo-detail behavior: prefer extending `RepoPage.tsx` only if it belongs to code/commit browsing; otherwise consider a separate page.
