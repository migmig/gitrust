# FRONTEND KNOWLEDGE BASE

## OVERVIEW
Vite + React + TypeScript UI for login, repo browsing, repo creation, and admin management.

## STRUCTURE
```text
frontend/
├── package.json
├── vite.config.ts
└── src/
    ├── App.tsx
    ├── api/client.ts
    ├── hooks/useAuth.ts
    ├── components/Header.tsx
    └── pages/
```

## WHERE TO LOOK
| Task | Location | Notes |
|---|---|---|
| Route map / guards | `src/App.tsx` | Inline `<Navigate />` auth gating |
| App bootstrap | `src/main.tsx` | BrowserRouter wrapper |
| API integration | `src/api/client.ts` | All backend calls and shared TS types |
| Auth lifecycle | `src/hooks/useAuth.ts` | Token bootstrap + login/register/logout |
| Shared shell | `src/components/Header.tsx` | Header nav and logout affordance |
| Route-level UI | `src/pages/` | See child doc |
| Global styles | `src/index.css` | Shared GitHub-like dark theme tokens |

## CONVENTIONS
- API base is `/api`; Vite dev server proxies that path to `http://localhost:3001`.
- `localStorage` holds the JWT token; the API client injects `Authorization: Bearer ...` automatically.
- No client-side state library. Most state is page-local plus `useAuth` for current user.
- Route protection is done inline in `App.tsx`, not via a dedicated auth wrapper component.
- Shared backend-facing types live in `src/api/client.ts`, not a separate `types/` directory.

## UNIQUE STYLES
- UI is intentionally compact and page-centric; fetch logic often lives directly in the page component.
- The same `api` client covers auth, repos, git, and admin, so frontend/backend contract drift shows up here first.
- Styling is centralized in one large `index.css` rather than component-scoped CSS modules.

## ANTI-PATTERNS
- Do not add ad hoc fetch calls outside `src/api/client.ts` unless there is a compelling reason.
- Do not introduce a second token storage/auth flow separate from `useAuth`.
- Do not repeat parent-level routing guidance inside page docs; keep `pages/AGENTS.md` focused on route screens.

## COMMANDS
```bash
cd frontend && npm install
cd frontend && npm run dev
cd frontend && npm run build
cd frontend && npm run lint
cd frontend && npm run preview
```

## NOTES
- `frontend/README.md` is mostly stock Vite guidance; use root `README.md` plus source files for project-specific behavior.
- No frontend test runner or test script was found.

## CHILD DOCS
- `src/pages/AGENTS.md`
