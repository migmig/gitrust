# GitRust

Gogs 스타일의 경량 Git 저장소 관리 시스템. SQLite 기반으로 별도 DB 설치 없이 바로 사용 가능.

## 기술 스택

- **Backend**: Rust (Axum + rusqlite + git2)
- **Frontend**: Vite + React + TypeScript
- **Database**: SQLite (파일 하나로 관리)
- **Authentication**: JWT (bcrypt 해싱)

## 기능

### 인증
- 회원가입 / 로그인 (JWT 토큰 기반)
- 첫 번째 가입자 자동 관리자 등록

### 저장소 관리
- 저장소 생성 (bare git repo 자동 초기화 + README.md)
- 저장소 목록 조회 (Public/Private)
- 저장소 삭제

### Git 기능
- 커밋 히스토리 조회 (페이지네이션)
- 파일 트리 탐색 (디렉토리/파일)
- 파일 내용 보기 (코드 뷰어)
- 브랜치 목록 및 전환

### 관리자
- 대시보드 통계 (유저/저장소 수)
- 유저 관리 (Admin 권한 부여/해제, 계정 활성화/비활성화, 삭제)
- 전체 저장소 관리 (삭제)

## 빌드 & 실행

### 요구사항
- Rust 1.87+ 권장
- Node.js 18+
- libgit2 개발 헤더/라이브러리

> 참고: 현재 저장소는 Rust 1.87 환경에서 `make run`까지 동작 확인했습니다.

### Makefile 사용
루트에서 아래 명령으로 설치, 빌드, 실행을 편하게 묶어 사용할 수 있습니다.

```bash
make install       # frontend 의존성 설치
make build         # frontend + backend 빌드
make run           # 전체 빌드 후 backend 서버 실행
make frontend-dev  # Vite 개발 서버 실행
make lint          # frontend lint 실행
make clean         # frontend/dist, backend/target 정리
```

### 백엔드 빌드
```bash
cd backend
cargo build --release
```

### 프론트엔드 빌드
```bash
cd frontend
npm install
npm run build
```

### 실행
```bash
cd backend
GITRUST_PORT=3001 \
GITRUST_DB_PATH=gitrust.db \
GITRUST_REPO_PATH=./repositories \
GITRUST_JWT_SECRET=your-secret-key \
./target/release/gitrust-backend
```

또는 루트에서 바로:

```bash
make run
```

브라우저에서 `http://localhost:3001` 접속.

## 환경변수

| 변수 | 기본값 | 설명 |
|------|--------|------|
| `GITRUST_PORT` | 3001 | 서버 포트 |
| `GITRUST_DB_PATH` | gitrust.db | SQLite DB 파일 경로 |
| `GITRUST_REPO_PATH` | ./repositories | Git 저장소 저장 디렉토리 |
| `GITRUST_JWT_SECRET` | (내장 기본값) | JWT 서명 키 (프로덕션에서 반드시 변경) |

## API 엔드포인트

### Auth
- `POST /api/auth/register` - 회원가입
- `POST /api/auth/login` - 로그인
- `GET /api/auth/me` - 현재 유저 정보

### Repositories
- `GET /api/repos` - 저장소 목록
- `POST /api/repos` - 저장소 생성
- `GET /api/repos/:owner/:name` - 저장소 상세
- `DELETE /api/repos/:owner/:name` - 저장소 삭제

### Git
- `GET /api/git/:owner/:name/commits` - 커밋 목록
- `GET /api/git/:owner/:name/commits/:oid` - 커밋 상세
- `GET /api/git/:owner/:name/tree` - 파일 트리
- `GET /api/git/:owner/:name/blob/*path` - 파일 내용
- `GET /api/git/:owner/:name/branches` - 브랜치 목록

### Admin
- `GET /api/admin/stats` - 통계
- `GET /api/admin/users` - 유저 목록
- `PUT /api/admin/users/:id` - 유저 수정
- `DELETE /api/admin/users/:id` - 유저 삭제
- `GET /api/admin/repos` - 전체 저장소 목록
- `DELETE /api/admin/repos/:id` - 저장소 삭제

## 프로젝트 구조

```
gitrust/
├── backend/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs          # 서버 엔트리, 라우팅
│       ├── db.rs            # SQLite 스키마 초기화
│       ├── auth.rs          # JWT 토큰 생성/검증
│       ├── models.rs        # 데이터 모델 & DTO
│       └── routes/
│           ├── auth.rs      # 인증 API
│           ├── repos.rs     # 저장소 CRUD API
│           ├── git.rs       # Git 조회 API
│           └── admin.rs     # 관리자 API
├── frontend/
│   ├── package.json
│   ├── vite.config.ts
│   └── src/
│       ├── App.tsx
│       ├── api/client.ts    # API 클라이언트
│       ├── hooks/useAuth.ts # 인증 훅
│       ├── components/
│       │   └── Header.tsx
│       └── pages/
│           ├── LoginPage.tsx
│           ├── DashboardPage.tsx
│           ├── NewRepoPage.tsx
│           ├── RepoPage.tsx
│           └── AdminPage.tsx
└── README.md
```
