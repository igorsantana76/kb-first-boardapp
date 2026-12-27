# KeyBoard — developer entry points. Run `make help` or read README.md.
#
# Server lifecycle (implemented in scripts/dev-stack.sh):
#   make dev         foreground (Ctrl+C stops it)
#   make up          background (frees the terminal; stop with `make down`)
#   make down        stops only what make started (verified PIDs, never others)
#   make status      shows registered instances and port state
#   make demo-up     down + wipe local DBs + up in background with fresh seed
#   make demo-reset  down + wipe local DBs/logs (clean slate for debugging)
#
# Nothing is ever force-killed: if a port is busy, the command fails with a
# clear message and changes nothing.

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.ONESHELL:
.DEFAULT_GOAL := help

# Cargo installed through rustup lives in ~/.cargo/bin; prepending it here
# makes every target work even before the directory is added to the shell PATH.
export PATH := $(HOME)/.cargo/bin:$(PATH)

BACKEND_DIR := backend
FRONTEND_DIR := frontend
E2E_DIR := e2e
DATA_DIR := data

# Overridable from the environment or command line, e.g. `SEED_DEMO=true make dev`.
# Default ports avoid 3000/5173, often taken by other local projects.
PORT ?= 3100
FRONTEND_PORT ?= 5174
HOST ?= 127.0.0.1
DATABASE_URL ?= sqlite://./$(DATA_DIR)/dev.db
SEED_DEMO ?= false
RUST_LOG ?= kb_backend=info,tower_http=info

DEV_DB := $(DATA_DIR)/dev.db
# Environment forwarded to scripts/dev-stack.sh by the stack targets.
STACK_ENV := HOST="$(HOST)" PORT="$(PORT)" FRONTEND_PORT="$(FRONTEND_PORT)" DATABASE_URL="$(DATABASE_URL)" SEED_DEMO="$(SEED_DEMO)" RUST_LOG="$(RUST_LOG)"

.PHONY: help setup dev up down status dev-back dev-front test test-unit test-integration test-e2e demo demo-up demo-reset lint build clean

help:
	@echo "KeyBoard — comandos disponíveis"
	@echo ""
	@echo "  make setup             Cria ./data, instala dependências do frontend/e2e e o Chromium do Playwright"
	@echo "  make dev               Roda backend (porta $(PORT)) e frontend (porta $(FRONTEND_PORT)) em primeiro plano (Ctrl+C para parar)"
	@echo "  make up                Sobe o KeyBoard em segundo plano (libera o terminal; pare com make down)"
	@echo "  make down              Para o KeyBoard iniciado por make dev/up/demo-up (não toca em outros processos)"
	@echo "  make status            Mostra as instâncias do KeyBoard e o estado das portas $(PORT)/$(FRONTEND_PORT)"
	@echo "  make demo-up           Derruba, zera os bancos e sobe em segundo plano com o board de demonstração novo"
	@echo "  make demo-reset        Para o KeyBoard e zera bancos/logs locais (para depurar do zero)"
	@echo "  make dev-back          Roda só o backend Rust em http://127.0.0.1:$(PORT)"
	@echo "  make dev-front         Roda só o frontend Vite em http://127.0.0.1:$(FRONTEND_PORT)"
	@echo "  make test              Roda testes unitários + testes de integração"
	@echo "  make test-unit         Testes unitários do Rust (--lib) e do frontend (Vitest)"
	@echo "  make test-integration  Testes de integração do backend (SQLite real)"
	@echo "  make test-e2e          Sobe backend (banco novo com seed) + frontend, roda Playwright e derruba tudo"
	@echo "  make demo              Roda make test-e2e e mostra as URLs para explorar manualmente"
	@echo "  make lint              cargo fmt --check, cargo clippy -D warnings e svelte-check"
	@echo "  make build             Gera frontend/dist e o binário release do backend"
	@echo "  make clean             Para o KeyBoard e remove artefatos locais (bancos, dist, relatórios)"
	@echo ""
	@echo "Portas ocupadas? Nada é derrubado à força. Use 'make down' se for o KeyBoard, ou:"
	@echo "  make up PORT=3200 FRONTEND_PORT=5180"

# ---------------------------------------------------------------------------
# Setup
# ---------------------------------------------------------------------------

setup:
	@echo "==> Criando $(DATA_DIR)/ e instalando dependências..."
	mkdir -p "$(DATA_DIR)"
	npm --prefix "$(FRONTEND_DIR)" install
	npm --prefix "$(E2E_DIR)" install
	cd "$(E2E_DIR)" && npx playwright install chromium
	@echo ""
	@echo "Ambiente pronto. Rode 'make demo-up' (ou 'SEED_DEMO=true make dev') e abra http://127.0.0.1:$(FRONTEND_PORT)."

# ---------------------------------------------------------------------------
# Development servers
# ---------------------------------------------------------------------------

dev:
	@$(STACK_ENV) ./scripts/dev-stack.sh dev

up:
	@$(STACK_ENV) ./scripts/dev-stack.sh up

down:
	@HOST="$(HOST)" PORT="$(PORT)" FRONTEND_PORT="$(FRONTEND_PORT)" ./scripts/dev-stack.sh down

status:
	@HOST="$(HOST)" PORT="$(PORT)" FRONTEND_PORT="$(FRONTEND_PORT)" ./scripts/dev-stack.sh status

demo-up:
	@HOST="$(HOST)" PORT="$(PORT)" FRONTEND_PORT="$(FRONTEND_PORT)" RUST_LOG="$(RUST_LOG)" ./scripts/dev-stack.sh demo-up

demo-reset:
	@HOST="$(HOST)" PORT="$(PORT)" FRONTEND_PORT="$(FRONTEND_PORT)" ./scripts/dev-stack.sh reset

dev-back:
	@if ss -ltn 2>/dev/null | awk 'NR>1 {print $$4}' | grep -Eq "[:.]$(PORT)$$"; then echo "ERRO: a porta $(PORT) já está em uso. Se for o KeyBoard, rode 'make down'; ou use PORT=3200. Nada foi alterado." >&2; exit 1; fi
	@mkdir -p "$(DATA_DIR)"
	@echo "==> Backend em http://127.0.0.1:$(PORT) (DATABASE_URL=$(DATABASE_URL), SEED_DEMO=$(SEED_DEMO))"
	DATABASE_URL="$(DATABASE_URL)" HOST="$(HOST)" PORT="$(PORT)" SEED_DEMO="$(SEED_DEMO)" RUST_LOG="$(RUST_LOG)" \
		cargo run --manifest-path "$(BACKEND_DIR)/Cargo.toml"

dev-front:
	@if ss -ltn 2>/dev/null | awk 'NR>1 {print $$4}' | grep -Eq "[:.]$(FRONTEND_PORT)$$"; then echo "ERRO: a porta $(FRONTEND_PORT) já está em uso. Se for o KeyBoard, rode 'make down'; ou use FRONTEND_PORT=5180. Nada foi alterado." >&2; exit 1; fi
	@echo "==> Frontend (Vite) em http://127.0.0.1:$(FRONTEND_PORT) — proxy para http://127.0.0.1:$(PORT)"
	VITE_DEV_PORT="$(FRONTEND_PORT)" VITE_BACKEND_URL="http://127.0.0.1:$(PORT)" npm --prefix "$(FRONTEND_DIR)" run dev

# ---------------------------------------------------------------------------
# Tests
# ---------------------------------------------------------------------------

test-unit:
	@echo "==> Testes unitários do backend (Rust --lib)..."
	cargo test --manifest-path "$(BACKEND_DIR)/Cargo.toml" --lib
	@echo "==> Testes unitários do frontend (Vitest)..."
	npm --prefix "$(FRONTEND_DIR)" run test:unit

test-integration:
	@echo "==> Testes de integração do backend (SQLite real)..."
	cargo test --manifest-path "$(BACKEND_DIR)/Cargo.toml" --test '*'

test: test-unit test-integration

test-e2e:
	@HOST="$(HOST)" PORT="$(PORT)" FRONTEND_PORT="$(FRONTEND_PORT)" DEMO_DB="$(DATA_DIR)/demo.db" RUST_LOG="$(RUST_LOG)" \
		./scripts/dev-stack.sh e2e

demo: test-e2e
	@echo ""
	@echo "======================================================================"
	@echo " Demonstração validada: suíte E2E verde contra um banco SQLite novo."
	@echo ""
	@echo " Para explorar manualmente com dados novos:"
	@echo "   make demo-up    (derruba, zera e sobe em segundo plano; pare com make down)"
	@echo "   ou: SEED_DEMO=true make dev"
	@echo ""
	@echo " Depois abra no navegador:"
	@echo "   App:      http://127.0.0.1:$(FRONTEND_PORT)"
	@echo "   API docs: http://127.0.0.1:$(PORT)/scalar"
	@echo "   OpenAPI:  http://127.0.0.1:$(PORT)/openapi.json"
	@echo "   Health:   http://127.0.0.1:$(PORT)/health"
	@echo ""
	@echo " O banco de desenvolvimento fica em ./$(DEV_DB) (use 'make demo-reset' para"
	@echo " zerar; o seed é idempotente)."
	@echo "======================================================================"

# ---------------------------------------------------------------------------
# Quality & build
# ---------------------------------------------------------------------------

lint:
	@echo "==> cargo fmt --check"
	cargo fmt --manifest-path "$(BACKEND_DIR)/Cargo.toml" --check
	@echo "==> cargo clippy --all-targets -- -D warnings"
	cargo clippy --manifest-path "$(BACKEND_DIR)/Cargo.toml" --all-targets -- -D warnings
	@echo "==> Frontend: svelte-check (TypeScript strict + Svelte a11y)"
	npm --prefix "$(FRONTEND_DIR)" run check

build:
	@echo "==> Build de produção do frontend..."
	npm --prefix "$(FRONTEND_DIR)" run build
	@echo "==> Build release do backend..."
	cargo build --manifest-path "$(BACKEND_DIR)/Cargo.toml" --release
	@echo ""
	@echo "Artefatos gerados:"
	@echo "  $(FRONTEND_DIR)/dist/"
	@echo "  $(BACKEND_DIR)/target/release/kb-backend"

clean:
	@HOST="$(HOST)" PORT="$(PORT)" FRONTEND_PORT="$(FRONTEND_PORT)" ./scripts/dev-stack.sh down >/dev/null 2>&1 || true
	rm -rf "$(DATA_DIR)"/*.db "$(DATA_DIR)"/*.db-wal "$(DATA_DIR)"/*.db-shm "$(DATA_DIR)/run" \
		"$(FRONTEND_DIR)/dist" "$(E2E_DIR)/playwright-report" "$(E2E_DIR)/test-results"
	@echo "Artefatos locais removidos (node_modules e backend/target preservados)."
