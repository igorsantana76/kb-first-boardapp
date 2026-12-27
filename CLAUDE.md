# CLAUDE.md

Read **[AGENTS.md](./AGENTS.md)** first — it is the full contract (architecture,
SDD workflow, backend/frontend rules, Definition of Done).

## Key commands (run from the repo root)

```bash
make setup          # one-time: data dir, npm deps, Playwright Chromium
make demo-up        # down + wipe local DBs + start in background with fresh demo board
make dev            # foreground: backend :3100 + frontend :5174 (SEED_DEMO=true make dev)
make up             # start in background (stop with `make down`)
make down           # stop the KeyBoard started by make (never other processes)
make status         # show running instances and port state
make demo-reset     # stop + wipe local DBs/logs (clean slate for debugging)
make test           # Rust unit + Vitest + Rust integration
make test-e2e       # fresh seeded DB + backend + Vite + Playwright, then cleanup (ports must be free)
make demo           # test-e2e + URLs for manual exploration
make lint           # cargo fmt --check, clippy -D warnings, svelte-check
make build          # frontend/dist + backend release binary
```

- Default ports: `3100` (API) and `5174` (Vite). If they are busy, `make dev`,
  `make up`, `make demo-up` and `make demo`/`test-e2e` **fail with a clear
  message and change nothing**. Use `make down` to stop this repo's stack, or
  pick free ports: `make up PORT=3200 FRONTEND_PORT=5180`. Never kill other
  projects' processes.
- Current active spec: **`docs/specs/002-keyboard-cheatsheet-and-tutorial.md`**
  (implemented: shortcut cheat sheet + guided tutorial + up/down/demo-up/
  demo-reset lifecycle). Base slice: `docs/specs/001-boards-columns-cards-mvp.md`.
  Next spec to write: `003-sprints-and-backlog.md`.
- Non-negotiables: SDD (spec before code), Svelte 5 **Runes only**, strict
  TypeScript, zero `unwrap()` in Rust handlers, every route documented with
  Utoipa, `Esc` always restores focus, 44px touch targets, 0 svelte-check
  warnings, cheatsheet/help/tutorial kept in sync with every shortcut change.
- Server lifecycle lives in `scripts/dev-stack.sh` (PID files in `data/run/`,
  logs in `data/run/*.log`).
- Git (mandatory): **never commit or push to `main`**. Work on a branch
  (`git switch -c feat/<slug>` from an up-to-date `main`), push the branch
  (`git push -u origin <branch>`) and send the owner the PR link
  `https://github.com/igorsantana76/kb-first-boardapp/pull/new/<branch>`.
  CI runs on the PR; the owner reviews and merges. Never merge or force-push.
- Do not use `sudo`.

## Comunicação com o dono

O dono está aprendendo Linux: responda em português, diga exatamente onde
rodar cada comando e o que esperar, sem jargão sem explicação.
