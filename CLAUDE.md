# CLAUDE.md

Read **[AGENTS.md](./AGENTS.md)** first — it is the full contract (architecture,
SDD workflow, backend/frontend rules, Definition of Done).

## Key commands (run from the repo root)

```bash
make setup          # one-time: data dir, npm deps, Playwright Chromium
make dev            # backend :3000 + frontend :5173 (SEED_DEMO=true make dev)
make test           # Rust unit + Vitest + Rust integration
make test-e2e       # fresh seeded DB + backend + Vite + Playwright, then cleanup
make demo           # test-e2e + URLs for manual exploration
make lint           # cargo fmt --check, clippy -D warnings, svelte-check
make build          # frontend/dist + backend release binary
```

- Ports busy? Use free ones: `make demo PORT=3100 FRONTEND_PORT=5174` (same for
  `make dev`). Never kill other projects' processes to free port 3000.
- Current active spec: **`docs/specs/001-boards-columns-cards-mvp.md`** (Vertical
  Slice 1 — implemented). Next spec to write: `002-sprints-and-backlog.md`.
- Non-negotiables: SDD (spec before code), Svelte 5 **Runes only**, strict
  TypeScript, zero `unwrap()` in Rust handlers, every route documented with
  Utoipa, `Esc` always restores focus, 44px touch targets, 0 svelte-check
  warnings.
- Do not run `git push` — the owner pushes. Do not use `sudo`.

## Comunicação com o dono

O dono está aprendendo Linux: responda em português, diga exatamente onde
rodar cada comando e o que esperar, sem jargão sem explicação.
