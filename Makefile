SHELL := /bin/sh

FRONTEND_DIR := frontend
BACKEND_DIR := backend
BACKEND_BIN := $(BACKEND_DIR)/target/release/gitrust-backend

GITRUST_PORT ?= 3001
GITRUST_DB_PATH ?= gitrust.db
GITRUST_REPO_PATH ?= ./repositories
GITRUST_JWT_SECRET ?= change-me

.PHONY: help install frontend-install frontend-build backend-build build run frontend-dev lint clean

help:
	@printf '%s\n' \
	  'Available targets:' \
	  '  make install         - Install frontend dependencies' \
	  '  make frontend-build  - Build frontend assets' \
	  '  make backend-build   - Build backend release binary' \
	  '  make build           - Build frontend and backend' \
	  '  make run             - Build everything and run backend server' \
	  '  make frontend-dev    - Start Vite dev server' \
	  '  make lint            - Run frontend lint' \
	  '  make clean           - Remove build artifacts'

install: frontend-install

frontend-install:
	npm --prefix "$(FRONTEND_DIR)" install

frontend-build: frontend-install
	npm --prefix "$(FRONTEND_DIR)" run build

backend-build:
	cargo build --release --manifest-path "$(BACKEND_DIR)/Cargo.toml"

build: frontend-build backend-build

run: build
	cd "$(BACKEND_DIR)" && \
	GITRUST_PORT="$(GITRUST_PORT)" \
	GITRUST_DB_PATH="$(GITRUST_DB_PATH)" \
	GITRUST_REPO_PATH="$(GITRUST_REPO_PATH)" \
	GITRUST_JWT_SECRET="$(GITRUST_JWT_SECRET)" \
	./target/release/gitrust-backend

frontend-dev: frontend-install
	npm --prefix "$(FRONTEND_DIR)" run dev

lint: frontend-install
	npm --prefix "$(FRONTEND_DIR)" run lint

clean:
	rm -rf "$(FRONTEND_DIR)/dist" "$(BACKEND_DIR)/target"
