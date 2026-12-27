# KeyBoard — developer entry points. Run `make help` or read README.md.
# Every recipe runs in a single bash shell (.ONESHELL) so traps and variables
# behave like in a regular script.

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
DATABASE_URL ?= sqlite://./$(DATA_DIR)/dev.db
HOST ?= 127.0.0.1
# Defaults avoid port 3000/5173, often taken by other local projects.
# Override freely: make dev PORT=3200 FRONTEND_PORT=5180
PORT ?= 3100
FRONTEND_PORT ?= 5174
SEED_DEMO ?= false
RUST_LOG ?= kb_backend=info,tower_http=info

DEV_DB := $(DATA_DIR)/dev.db
DEMO_DB := $(DATA_DIR)/demo.db
BACKEND_BIN := $(BACKEND_DIR)/target/debug/kb-backend
BACKEND_URL := http://127.0.0.1:$(PORT)
FRONTEND_URL := http://127.0.0.1:$(FRONTEND_PORT)

.PHONY: help setup dev dev-back dev-front test test-unit test-integration test-e2e demo lint build clean

help:
	@echo "KeyBoard — comandos disponíveis"
	@echo ""
	@echo "  make setup             Cria ./data, instala dependências do frontend/e2e e o Chromium do Playwright"
	@echo "  make dev               Roda backend (porta $(PORT)) e frontend (porta $(FRONTEND_PORT)) juntos"
	@echo "  make dev-back          Roda só o backend Rust em $(BACKEND_URL)"
	@echo "  make dev-front         Roda só o frontend Vite em $(FRONTEND_URL)"
	@echo "  make test              Roda testes unitários + testes de integração"
	@echo "  make test-unit         Testes unitários do Rust (--lib) e do frontend (Vitest)"
	@echo "  make test-integration  Testes de integração do backend (SQLite real)"
	@echo "  make test-e2e          Sobe backend (banco novo com seed) + frontend, roda Playwright e derruba tudo"
	@echo "  make demo              Roda make test-e2e e mostra as URLs para explorar manualmente"
	@echo "  make lint              cargo fmt --check, cargo clippy -D warnings e svelte-check"
	@echo "  make build             Gera frontend/dist e o binário release do backend"
	@echo "  make clean             Remove artefatos locais (bancos, dist, relatórios)"
	@echo ""
	@echo "Exemplos: SEED_DEMO=true make dev"
	@echo "          Portas ocupadas? make dev PORT=3200 FRONTEND_PORT=5180"
	@echo "          (vale para dev, test-e2e e demo: as URLs acompanham as portas)"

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
	@echo "Ambiente pronto. Rode 'SEED_DEMO=true make dev' e abra $(FRONTEND_URL)."

# ---------------------------------------------------------------------------
# Development servers
# ---------------------------------------------------------------------------

dev-back:
	@mkdir -p "$(DATA_DIR)"
	@echo "==> Backend em $(BACKEND_URL) (DATABASE_URL=$(DATABASE_URL), SEED_DEMO=$(SEED_DEMO))"
	DATABASE_URL="$(DATABASE_URL)" HOST="$(HOST)" PORT="$(PORT)" SEED_DEMO="$(SEED_DEMO)" RUST_LOG="$(RUST_LOG)" \
		cargo run --manifest-path "$(BACKEND_DIR)/Cargo.toml"

dev-front:
	@echo "==> Frontend (Vite) em $(FRONTEND_URL) — proxy para $(BACKEND_URL)"
	VITE_DEV_PORT="$(FRONTEND_PORT)" VITE_BACKEND_URL="$(BACKEND_URL)" npm --prefix "$(FRONTEND_DIR)" run dev

dev:
	@BACK_PID=""; FRONT_PID=""
	trap 'for pid in $$BACK_PID $$FRONT_PID; do [ -n "$$pid" ] && kill "$$pid" 2>/dev/null || true; done; wait 2>/dev/null || true' EXIT INT TERM
	$(MAKE) --no-print-directory dev-back & BACK_PID=$$!
	$(MAKE) --no-print-directory dev-front & FRONT_PID=$$!
	wait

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
	@mkdir -p "$(DATA_DIR)"
	rm -f "$(DEMO_DB)" "$(DEMO_DB)-wal" "$(DEMO_DB)-shm"
	E2E_BACK_PID=""; E2E_FRONT_PID=""
	cleanup() {
		for pid in $$E2E_BACK_PID $$E2E_FRONT_PID; do
			if [ -n "$$pid" ] && kill -0 "$$pid" 2>/dev/null; then
				kill "$$pid" 2>/dev/null || true
			fi
		done
		wait 2>/dev/null || true
	}
	wait_for() {
		# Polls until the URL answers with the expected marker, so a different
		# server already listening on that port can never be mistaken for ours.
		local url="$$1" name="$$2" pid="$$3" marker="$$4" attempts=0
		until curl -fsS "$$url" 2>/dev/null | grep -q "$$marker"; do
			if ! kill -0 "$$pid" 2>/dev/null; then
				echo "ERRO: $$name (pid $$pid) encerrou antes de ficar pronto em $$url." >&2
				echo "      A porta pode estar em uso por outro processo. Tente portas livres:" >&2
				echo "      make test-e2e PORT=3200 FRONTEND_PORT=5180" >&2
				exit 1
			fi
			attempts=$$((attempts + 1))
			if [ "$$attempts" -ge 240 ]; then
				echo "ERRO: timeout (120s) aguardando $$name em $$url" >&2
				exit 1
			fi
			sleep 0.5
		done
	}
	trap cleanup EXIT INT TERM
	@echo "==> Compilando o backend (debug)..."
	cargo build --manifest-path "$(BACKEND_DIR)/Cargo.toml" --quiet
	@echo "==> Subindo backend em $(BACKEND_URL) com banco novo $(DEMO_DB) (SEED_DEMO=true)..."
	DATABASE_URL="sqlite://./$(DEMO_DB)" HOST="$(HOST)" PORT="$(PORT)" SEED_DEMO="true" RUST_LOG="$(RUST_LOG)" \
		"$(BACKEND_BIN)" &
	E2E_BACK_PID=$$!
	wait_for "$(BACKEND_URL)/health" "backend" "$$E2E_BACK_PID" '"status":"ok"'
	@echo "==> Subindo frontend (Vite) em $(FRONTEND_URL)..."
	( cd "$(FRONTEND_DIR)" && VITE_DEV_PORT="$(FRONTEND_PORT)" VITE_BACKEND_URL="$(BACKEND_URL)" exec ./node_modules/.bin/vite ) &
	E2E_FRONT_PID=$$!
	wait_for "$(FRONTEND_URL)/" "frontend" "$$E2E_FRONT_PID" 'id="app"'
	@echo "==> Executando Playwright (Chromium) contra $(FRONTEND_URL)..."
	E2E_STATUS=0
	E2E_BASE_URL="$(FRONTEND_URL)" npm --prefix "$(E2E_DIR)" test || E2E_STATUS=$$?
	exit "$$E2E_STATUS"

demo: test-e2e
	@echo ""
	@echo "======================================================================"
	@echo " Demonstração validada: suíte E2E verde contra um banco SQLite novo."
	@echo ""
	@echo " Para explorar manualmente:"
	@echo "   SEED_DEMO=true make dev"
	@echo ""
	@echo " Depois abra no navegador:"
	@echo "   App:      $(FRONTEND_URL)"
	@echo "   API docs: $(BACKEND_URL)/scalar"
	@echo "   OpenAPI:  $(BACKEND_URL)/openapi.json"
	@echo "   Health:   $(BACKEND_URL)/health"
	@echo ""
	@echo " O banco de desenvolvimento fica em ./$(DEV_DB) (remova-o para"
	@echo " recomeçar do zero; o seed é idempotente)."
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
	rm -rf "$(DATA_DIR)"/*.db "$(DATA_DIR)"/*.db-wal "$(DATA_DIR)"/*.db-shm \
		"$(FRONTEND_DIR)/dist" "$(E2E_DIR)/playwright-report" "$(E2E_DIR)/test-results"
	@echo "Artefatos locais removidos (node_modules e backend/target preservados)."
