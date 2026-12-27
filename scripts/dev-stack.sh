#!/usr/bin/env bash
# KeyBoard dev stack helper, used by the Makefile targets:
#   dev, up, down, status, test-e2e, demo-reset, demo-up
#
# Safety rules:
# - Never kills processes it did not start. PIDs come from data/run/*.pid (or,
#   as a fallback for instances started by older Makefiles, from the listening
#   socket on our own ports) and are verified against the expected command line
#   (path inside this repository) before any signal is sent.
# - If a required port is already in use, prints an error and exits without
#   touching anything. Use `make down` to stop this repository's stack or pick
#   other ports (PORT=... FRONTEND_PORT=...).
set -Eeuo pipefail

# rustup installs cargo in ~/.cargo/bin; make sure it is found even when this
# script is invoked directly from a shell that has not sourced ~/.cargo/env.
export PATH="$HOME/.cargo/bin:$PATH"

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT_DIR"

DATA_DIR="${DATA_DIR:-data}"
# Absolute data dir: pid/log paths are used from subshells that cd elsewhere.
case "$DATA_DIR" in
  /*) DATA_DIR_ABS="$DATA_DIR" ;;
  *) DATA_DIR_ABS="$ROOT_DIR/$DATA_DIR" ;;
esac
RUN_DIR="$DATA_DIR_ABS/run"
BACKEND_PID_FILE="$RUN_DIR/backend.pid"
FRONTEND_PID_FILE="$RUN_DIR/frontend.pid"
BACKEND_LOG="$RUN_DIR/backend.log"
FRONTEND_LOG="$RUN_DIR/frontend.log"

BACKEND_BIN="$ROOT_DIR/backend/target/debug/kb-backend"
VITE_BIN="$ROOT_DIR/frontend/node_modules/.bin/vite"

BACKEND_MARKER='"status":"ok"'
FRONTEND_MARKER='id="app"'

HOST="${HOST:-127.0.0.1}"
PORT="${PORT:-3100}"
FRONTEND_PORT="${FRONTEND_PORT:-5174}"
DATABASE_URL="${DATABASE_URL:-sqlite://./data/dev.db}"
APP_DB_URL="sqlite://${DATA_DIR}/dev.db"
SEED_DEMO="${SEED_DEMO:-false}"
RUST_LOG="${RUST_LOG:-kb_backend=info,tower_http=info}"
DEMO_DB="${DEMO_DB:-$DATA_DIR/demo.db}"

BACKEND_URL="http://127.0.0.1:${PORT}"
FRONTEND_URL="http://127.0.0.1:${FRONTEND_PORT}"

BACKEND_PID=""
FRONTEND_PID=""
STOPPED_ANY=0

log() { printf '==> %s\n' "$*"; }
warn() { printf 'AVISO: %s\n' "$*" >&2; }
die() {
  printf 'ERRO: %s\n' "$*" >&2
  exit 1
}

# ---------------------------------------------------------------------------
# Inspection helpers (read-only)
# ---------------------------------------------------------------------------

port_in_use() {
  local port="$1"
  if command -v ss >/dev/null 2>&1; then
    ss -ltn 2>/dev/null | awk 'NR>1 {print $4}' | grep -Eq "[:.]${port}$"
  else
    local rc=0
    curl -s -o /dev/null --max-time 1 "http://127.0.0.1:${port}/" || rc=$?
    [ "$rc" -ne 7 ]
  fi
}

# PID of the process listening on <port> (empty when unknown / not ours).
pid_on_port() {
  local port="$1"
  if command -v ss >/dev/null 2>&1; then
    ss -ltnp 2>/dev/null |
      awk -v suffix=":${port}" 'NR>1 && substr($4, length($4) - length(suffix) + 1) == suffix { print $0 }' |
      grep -o 'pid=[0-9]*' | head -1 | cut -d= -f2 || true
  elif command -v lsof >/dev/null 2>&1; then
    lsof -ti "tcp:${port}" -sTCP:LISTEN 2>/dev/null | head -1 || true
  fi
}

read_pid() {
  local file="$1" pid
  [ -f "$file" ] || return 1
  pid="$(tr -dc '0-9' <"$file" 2>/dev/null || true)"
  [ -n "$pid" ] || return 1
  printf '%s' "$pid"
}

pid_alive() {
  local pid="${1:-}"
  [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null
}

proc_cwd() {
  local pid="$1"
  if [ -e "/proc/$pid/cwd" ]; then
    readlink -f "/proc/$pid/cwd" 2>/dev/null || true
  fi
}

# A PID only counts as "ours" when its command line AND working directory
# prove it belongs to this repository. This protects other projects' servers.
matches_kind() {
  local pid="$1" kind="$2" args cwd
  pid_alive "$pid" || return 1
  args="$(ps -p "$pid" -o args= 2>/dev/null || true)"
  cwd="$(proc_cwd "$pid")"
  case "$kind" in
    backend)
      [[ "$args" == *"kb-backend"* ]] || return 1
      [[ "$cwd" == "$ROOT_DIR" || "$args" == *"$ROOT_DIR/backend/"* || "$args" == *"backend/target/debug/kb-backend"* ]]
      ;;
    frontend)
      [[ "$args" == *".bin/vite"* || "$args" == *"vite/bin/vite.js"* ]] || return 1
      [[ "$cwd" == "$ROOT_DIR/frontend" || "$args" == *"$ROOT_DIR/frontend/"* ]]
      ;;
    *)
      return 1
      ;;
  esac
}

running_instances() {
  local pid
  if pid="$(read_pid "$BACKEND_PID_FILE")" && matches_kind "$pid" backend; then
    printf 'backend (pid %s, porta %s)\n' "$pid" "$PORT"
  fi
  if pid="$(read_pid "$FRONTEND_PID_FILE")" && matches_kind "$pid" frontend; then
    printf 'frontend (pid %s, porta %s)\n' "$pid" "$FRONTEND_PORT"
  fi
}

running_summary() {
  running_instances | tr '\n' ';' | sed 's/;$//; s/;/; /g'
}

ensure_ports_free() {
  local cmd="${1:-dev}" busy=0 running
  if port_in_use "$PORT"; then
    printf 'ERRO: a porta %s (backend) já está em uso.\n' "$PORT" >&2
    busy=1
  fi
  if port_in_use "$FRONTEND_PORT"; then
    printf 'ERRO: a porta %s (frontend) já está em uso.\n' "$FRONTEND_PORT" >&2
    busy=1
  fi
  [ "$busy" -eq 0 ] && return 0

  running="$(running_summary || true)"
  if [ -n "$running" ]; then
    printf '      O KeyBoard já está rodando: %s.\n' "$running" >&2
    printf '      Para parar: make down\n' >&2
  else
    printf '      Se for o KeyBoard (ex.: um make dev em outro terminal): pare com Ctrl+C ou rode make down.\n' >&2
    printf '      Se for outro programa: pare-o ou use outras portas, ex.:\n' >&2
    printf '      make %s PORT=3200 FRONTEND_PORT=5180\n' "$cmd" >&2
  fi
  printf '      Nada foi alterado.\n' >&2
  exit 1
}

# ---------------------------------------------------------------------------
# Stopping
# ---------------------------------------------------------------------------

wait_pid_exit() {
  local pid="$1"
  for _ in $(seq 1 50); do
    pid_alive "$pid" || return 0
    sleep 0.1
  done
  return 1
}

terminate_pid() {
  local pid="$1"
  pid_alive "$pid" || return 0
  kill "$pid" 2>/dev/null || true
  if ! wait_pid_exit "$pid"; then
    kill -9 "$pid" 2>/dev/null || true
    sleep 0.2
  fi
}

stop_from_pidfile() {
  local name="$1" file="$2" pid
  if ! pid="$(read_pid "$file")"; then
    rm -f "$file"
    return 0
  fi
  if ! pid_alive "$pid"; then
    rm -f "$file"
    return 0
  fi
  if ! matches_kind "$pid" "$name"; then
    warn "pid $pid em $file não é o $name deste repositório; arquivo removido sem encerrar o processo."
    rm -f "$file"
    return 0
  fi
  printf '==> Parando %s (pid %s)...\n' "$name" "$pid"
  terminate_pid "$pid"
  rm -f "$file"
  STOPPED_ANY=1
}

# Fallback for KeyBoard instances started before pid files existed: only
# matches processes listening on our ports whose command line / working
# directory prove they belong to this repository.
stop_orphan_on_port() {
  local name="$1" port="$2" pid
  pid="$(pid_on_port "$port" || true)"
  [ -n "$pid" ] || return 0
  matches_kind "$pid" "$name" || return 0
  printf '==> Parando %s (pid %s, porta %s, sem arquivo de pid)...\n' "$name" "$pid" "$port"
  terminate_pid "$pid"
  STOPPED_ANY=1
}

cmd_down() {
  mkdir -p "$RUN_DIR"
  STOPPED_ANY=0
  stop_from_pidfile "backend" "$BACKEND_PID_FILE"
  stop_from_pidfile "frontend" "$FRONTEND_PID_FILE"
  stop_orphan_on_port "backend" "$PORT"
  stop_orphan_on_port "frontend" "$FRONTEND_PORT"
  rm -f "$BACKEND_PID_FILE" "$FRONTEND_PID_FILE"
  if [ "$STOPPED_ANY" -eq 1 ]; then
    echo "KeyBoard parado."
  else
    echo "Nada rodando do KeyBoard nas portas ${PORT}/${FRONTEND_PORT} (nada foi alterado)."
  fi
  if port_in_use "$PORT"; then
    warn "a porta $PORT continua em uso por um processo que não é o backend deste repositório (não será encerrado)."
  fi
  if port_in_use "$FRONTEND_PORT"; then
    warn "a porta $FRONTEND_PORT continua em uso por um processo que não é o frontend deste repositório (não será encerrado)."
  fi
}

cmd_status() {
  local instances pid name port entry
  instances="$(running_instances || true)"
  if [ -n "$instances" ]; then
    echo "KeyBoard — instâncias registradas (make dev/up/demo-up/e2e):"
    while IFS= read -r line; do printf '  %s\n' "$line"; done <<<"$instances"
  else
    echo "KeyBoard — nenhuma instância registrada em $RUN_DIR."
  fi
  for entry in "backend:$PORT" "frontend:$FRONTEND_PORT"; do
    name="${entry%%:*}"
    port="${entry##*:}"
    if port_in_use "$port"; then
      pid="$(pid_on_port "$port" || true)"
      printf '  porta %s (%s): EM USO%s\n' "$port" "$name" "${pid:+ (pid $pid)}"
    else
      printf '  porta %s (%s): livre\n' "$port" "$name"
    fi
  done
}

# ---------------------------------------------------------------------------
# Starting
# ---------------------------------------------------------------------------

require_frontend_deps() {
  [ -x "$VITE_BIN" ] || die "Dependências do frontend ausentes. Rode 'make setup' primeiro."
}

build_backend() {
  log "Compilando o backend (debug)..."
  cargo build --manifest-path backend/Cargo.toml --quiet
}

wait_for_http() {
  local url="$1" name="$2" pid="$3" marker="$4" attempts=0
  until curl -fsS --max-time 2 "$url" 2>/dev/null | grep -q "$marker"; do
    if ! pid_alive "$pid"; then
      printf 'ERRO: %s (pid %s) encerrou antes de ficar pronto em %s.\n' "$name" "$pid" "$url" >&2
      return 1
    fi
    attempts=$((attempts + 1))
    if [ "$attempts" -ge 240 ]; then
      printf 'ERRO: timeout (120s) aguardando %s em %s.\n' "$name" "$url" >&2
      return 1
    fi
    sleep 0.5
  done
}

# launch_backend <database_url> <seed_demo> <logfile|->   (sets BACKEND_PID)
launch_backend() {
  local db_url="$1" seed="$2" out="$3"
  mkdir -p "$RUN_DIR"
  if [ "$out" = "-" ]; then
    DATABASE_URL="$db_url" HOST="$HOST" PORT="$PORT" SEED_DEMO="$seed" RUST_LOG="$RUST_LOG" "$BACKEND_BIN" &
  else
    : >"$out"
    nohup env DATABASE_URL="$db_url" HOST="$HOST" PORT="$PORT" SEED_DEMO="$seed" RUST_LOG="$RUST_LOG" \
      "$BACKEND_BIN" >>"$out" 2>&1 </dev/null &
  fi
  BACKEND_PID=$!
  printf '%s\n' "$BACKEND_PID" >"$BACKEND_PID_FILE"
}

# launch_frontend <logfile|->   (sets FRONTEND_PID)
launch_frontend() {
  local out="$1"
  mkdir -p "$RUN_DIR"
  if [ "$out" = "-" ]; then
    (cd "$ROOT_DIR/frontend" && exec env VITE_DEV_PORT="$FRONTEND_PORT" VITE_BACKEND_URL="$BACKEND_URL" "$VITE_BIN") &
    FRONTEND_PID=$!
  else
    : >"$out"
    (
      cd "$ROOT_DIR/frontend"
      nohup env VITE_DEV_PORT="$FRONTEND_PORT" VITE_BACKEND_URL="$BACKEND_URL" "$VITE_BIN" >>"$out" 2>&1 </dev/null &
      echo $! >"$FRONTEND_PID_FILE"
    )
    FRONTEND_PID="$(read_pid "$FRONTEND_PID_FILE" || true)"
  fi
  printf '%s\n' "$FRONTEND_PID" >"$FRONTEND_PID_FILE"
}

# Kills the processes launched by THIS script invocation (never others).
cleanup() {
  trap - EXIT INT TERM
  local pid
  for pid in "$BACKEND_PID" "$FRONTEND_PID"; do
    if [ -n "$pid" ] && pid_alive "$pid"; then
      kill "$pid" 2>/dev/null || true
    fi
  done
  for _ in $(seq 1 30); do
    if ! pid_alive "$BACKEND_PID" && ! pid_alive "$FRONTEND_PID"; then
      break
    fi
    sleep 0.1
  done
  for pid in "$BACKEND_PID" "$FRONTEND_PID"; do
    if [ -n "$pid" ] && pid_alive "$pid"; then
      kill -9 "$pid" 2>/dev/null || true
    fi
  done
  rm -f "$BACKEND_PID_FILE" "$FRONTEND_PID_FILE"
  wait 2>/dev/null || true
}

print_urls() {
  local suffix="${1:-}"
  printf '\nKeyBoard no ar%s:\n' "$suffix"
  printf '  App:      %s\n' "$FRONTEND_URL"
  printf '  API docs: %s/scalar\n' "$BACKEND_URL"
  printf '  OpenAPI:  %s/openapi.json\n' "$BACKEND_URL"
}

# start_detached <database_url> <seed_demo> <label> <command-hint>
start_detached() {
  local db_url="$1" seed="$2" label="$3" cmd="$4"
  ensure_ports_free "$cmd"
  require_frontend_deps
  build_backend
  mkdir -p "$RUN_DIR"

  trap 'exit 130' INT TERM
  trap cleanup EXIT

  log "Subindo backend em $BACKEND_URL (banco: ${db_url#sqlite://}, SEED_DEMO=$seed)..."
  launch_backend "$db_url" "$seed" "$BACKEND_LOG"
  if ! wait_for_http "$BACKEND_URL/health" "backend" "$BACKEND_PID" "$BACKEND_MARKER"; then
    tail -n 8 "$BACKEND_LOG" >&2 || true
    exit 1
  fi

  log "Subindo frontend (Vite) em $FRONTEND_URL — proxy para $BACKEND_URL..."
  launch_frontend "$FRONTEND_LOG"
  if ! wait_for_http "$FRONTEND_URL/" "frontend" "$FRONTEND_PID" "$FRONTEND_MARKER"; then
    tail -n 12 "$FRONTEND_LOG" >&2 || true
    exit 1
  fi

  # Ready: leave the processes running when this script exits.
  trap - EXIT INT TERM
  print_urls "$label"
  printf '  Logs:     %s e %s\n' "$BACKEND_LOG" "$FRONTEND_LOG"
  printf '\nPara parar: make down\n'
}

refuse_if_running() {
  local reason="$1" running
  running="$(running_summary || true)"
  if [ -n "$running" ]; then
    printf 'ERRO: o KeyBoard já está rodando (%s).\n' "$running" >&2
    printf '      %s\n' "$reason" >&2
    printf '      Para parar: make down\n' >&2
    exit 1
  fi
}

cmd_up() {
  refuse_if_running "Nada foi alterado."
  start_detached "$DATABASE_URL" "$SEED_DEMO" "" "up"
}

cmd_dev() {
  refuse_if_running "Nada foi alterado (se for um 'make dev' em outro terminal, pare com Ctrl+C ou rode make down)."
  ensure_ports_free "dev"
  require_frontend_deps
  build_backend
  mkdir -p "$RUN_DIR"

  trap 'exit 130' INT TERM
  trap cleanup EXIT

  log "Subindo backend em $BACKEND_URL (banco: ${DATABASE_URL#sqlite://}, SEED_DEMO=$SEED_DEMO)..."
  launch_backend "$DATABASE_URL" "$SEED_DEMO" "-"
  wait_for_http "$BACKEND_URL/health" "backend" "$BACKEND_PID" "$BACKEND_MARKER"

  log "Subindo frontend (Vite) em $FRONTEND_URL — proxy para $BACKEND_URL"
  launch_frontend "-"
  wait_for_http "$FRONTEND_URL/" "frontend" "$FRONTEND_PID" "$FRONTEND_MARKER"

  print_urls ""
  echo ""
  echo "Pressione Ctrl+C para parar (ou rode 'make down' em outro terminal)."
  echo ""
  wait -n "$BACKEND_PID" "$FRONTEND_PID" || true
  echo "Um dos servidores encerrou; parando o outro..."
}

cmd_e2e() {
  refuse_if_running "O make test-e2e precisa subir os próprios servidores com banco novo."
  ensure_ports_free "test-e2e"
  require_frontend_deps
  [ -x "$ROOT_DIR/e2e/node_modules/.bin/playwright" ] || die "Dependências do e2e ausentes. Rode 'make setup' primeiro."

  mkdir -p "$DATA_DIR_ABS" "$RUN_DIR"
  rm -f "$DEMO_DB" "$DEMO_DB-wal" "$DEMO_DB-shm"

  trap 'exit 130' INT TERM
  trap cleanup EXIT

  build_backend

  log "Subindo backend em $BACKEND_URL com banco novo $DEMO_DB (SEED_DEMO=true)..."
  launch_backend "sqlite://${DEMO_DB}" "true" "-"
  wait_for_http "$BACKEND_URL/health" "backend" "$BACKEND_PID" "$BACKEND_MARKER" || exit 1

  log "Subindo frontend (Vite) em $FRONTEND_URL..."
  launch_frontend "-"
  wait_for_http "$FRONTEND_URL/" "frontend" "$FRONTEND_PID" "$FRONTEND_MARKER" || exit 1

  log "Executando Playwright (Chromium) contra $FRONTEND_URL..."
  local status=0
  E2E_BASE_URL="$FRONTEND_URL" npm --prefix e2e test || status=$?
  exit "$status"
}

# ---------------------------------------------------------------------------
# Reset commands
# ---------------------------------------------------------------------------

reset_data_files() {
  mkdir -p "$DATA_DIR_ABS"
  rm -f "$DATA_DIR_ABS"/*.db "$DATA_DIR_ABS"/*.db-wal "$DATA_DIR_ABS"/*.db-shm "$RUN_DIR"/*.log
  printf '==> Bancos e logs locais apagados (%s/*.db).\n' "$DATA_DIR"
}

cmd_reset() {
  cmd_down
  reset_data_files
  echo ""
  echo "Ambiente limpo. Próximos passos:"
  echo "  make demo-up              # sobe em segundo plano com o board de demonstração novo"
  echo "  SEED_DEMO=true make dev   # sobe em primeiro plano (Ctrl+C para parar)"
  echo "  make demo                 # roda a suíte E2E com banco novo"
}

cmd_demo_up() {
  cmd_down
  reset_data_files
  # Demo mode always starts from a brand-new dev database with the seed on.
  start_detached "$APP_DB_URL" "true" " (demonstração, banco novo)" "demo-up"
  printf '  Board:    "KeyBoard MVP" recém-criado (KB-1..KB-8)\n'
  printf '  Resetar:  make demo-reset   |   Parar: make down\n'
}

case "${1:-}" in
  up) cmd_up ;;
  down) cmd_down ;;
  status) cmd_status ;;
  dev) cmd_dev ;;
  e2e) cmd_e2e ;;
  reset) cmd_reset ;;
  demo-up) cmd_demo_up ;;
  *)
    echo "Uso: $0 {up|down|status|dev|e2e|reset|demo-up}" >&2
    exit 2
    ;;
esac
