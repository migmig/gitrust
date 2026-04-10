FROM node:20-bookworm-slim AS frontend-builder

WORKDIR /app/frontend

COPY frontend/package*.json ./
RUN npm ci

COPY frontend/ ./
RUN npm run build


FROM rust:1.87-bookworm AS backend-builder

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        pkg-config \
        libssl-dev \
        cmake \
        git \
    && rm -rf /var/lib/apt/lists/*

WORKDIR /app/backend

COPY backend/Cargo.toml backend/Cargo.lock ./
COPY backend/src ./src

RUN cargo build --release


FROM debian:bookworm-slim AS runtime

RUN apt-get update \
    && apt-get install -y --no-install-recommends \
        ca-certificates \
        git \
        libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --create-home --shell /usr/sbin/nologin gitrust

WORKDIR /app/backend

COPY --from=backend-builder /app/backend/target/release/gitrust-backend ./gitrust-backend
COPY --from=frontend-builder /app/frontend/dist /app/frontend/dist

RUN mkdir -p /app/backend/repositories \
    && mkdir -p /app/backend/data \
    && chown -R gitrust:gitrust /app

ENV GITRUST_PORT=3001 \
    GITRUST_DB_PATH=/app/backend/data/gitrust.db \
    GITRUST_REPO_PATH=/app/backend/repositories

USER gitrust

EXPOSE 3001

VOLUME ["/app/backend/repositories", "/app/backend/data"]

CMD ["./gitrust-backend"]
