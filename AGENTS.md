# AGENTS.md — KeyBoard agent contract

KeyBoard is a lightweight, **keyboard-first** Kanban/Scrum web app with full
parity for mouse and touch. This file is the contract every human or AI agent
follows when changing the repository. Read it before touching code.

## 1. Architecture at a glance

| Path | Responsibility |
|------|----------------|
| `backend/` | Rust (stable) API: Axum + Tokio + SQLx (SQLite) + Utoipa/Scalar |
| `frontend/` | Svelte 5 (Runes only) + Vite + strict TypeScript SPA |
| `e2e/` | Playwright (Chromium) end-to-end suite (keyboard, mouse, touch) |
| `docs/` | Architecture, design system, ubiquitous language, ADRs and **specs** |
| `docs/specs/` | Spec-Driven Development source of truth (`NNN-name.md`) |
| `.github/workflows/` | CI (backend, frontend, e2e) and tag-gated release template |
| `Makefile` | Single entry point for setup, dev, up/down, demo, tests, lint and build |
| `scripts/` | `dev-stack.sh`: server lifecycle (dev/up/down/status/e2e/reset) with verified PIDs |

Data flows in one direction: request → `routes/*` (validation, HTTP, SQL) →
`models/*` (shapes shared with OpenAPI) → SQLite. Pure logic lives in
`domain/` (currently fractional positioning). Frontend components never call
`fetch`; only `src/lib/api/client.ts` does.

## 2. Spec-Driven Development (SDD) — mandatory workflow

No ad-hoc schema or endpoint drift. For **every** feature or behaviour change:

1. **Spec first.** Create `docs/specs/NNN-kebab-name.md` from
   `docs/specs/000-template.md` (next free number) or update the existing spec
   that owns the behaviour. Write/review it *before* writing feature code.
   State context, goals, non-goals, data model, API contract, keyboard/mouse/
   touch UX, edge cases and acceptance criteria.
2. **Glossary.** Add or adjust domain terms in `docs/ubiquitous-language.md`
   (English for code/API, Portuguese for docs/UI).
3. **Data model.** Add a new migration under `backend/migrations/`
   (`NNNN_description.sql`). **Never edit or delete an applied migration** —
   SQLx checksums them. Migrations must keep `foreign_keys` and indexes in
   mind.
4. **Backend.** Implement/extend routes, models and domain logic. Every route
   change must update its `#[utoipa::path]` annotation (params, request body,
   responses, error bodies) so `/openapi.json` and `/scalar` stay accurate.
5. **Frontend.** Implement the UX in `frontend/src`, keeping the keyboard
   engine in `src/lib/keyboard/shortcuts.ts` as pure, unit-tested functions.
6. **Tests.** Add unit tests (Rust `--lib`, Vitest), integration tests against
   a real temporary SQLite database, and Playwright coverage for user-visible
   flows. New keyboard shortcuts need E2E proof.
7. **Docs.** Update `README.md` (Portuguese), the relevant `docs/*.md`, and
   the spec's status/acceptance criteria.
8. **Verify.** `make lint`, `make test`, `make test-e2e` (or `make demo`) must
   all pass before a task is considered done.
9. **Branch + PR.** Do the work on a branch (never on `main`), push the branch
   to `origin` and send the owner the PR link so CI runs; see section 7.

## 3. Backend rules (`backend/`)

- Rust stable, idiomatic code; `cargo fmt` and `cargo clippy --all-targets -- -D warnings` clean.
- **Zero `unwrap()`, `expect()` or `panic!` in request handlers.** Return
  `Result<_, AppError>`; map database errors with `?` (see `src/error.rs`).
- **SQLx parameterized queries only** (`?` placeholders + `.bind(...)`). Never
  interpolate user input into SQL strings.
- SQLite is always opened through `db::connect`/`db::init`: `journal_mode=WAL`,
  `foreign_keys=ON`, `busy_timeout=5000ms`, `synchronous=NORMAL`. Write
  transactions start with `BEGIN IMMEDIATE` (`pool.begin_with(...)`).
- Every handler is documented with `#[utoipa::path(...)]`: tag, operation id,
  params, `request_body`, and every status it can return (with `body =
  ErrorResponse` for errors). Register new routers with `OpenApiRouter` and
  `routes!(...)`.
- All request bodies go through `ApiJson<T>` so malformed JSON, wrong types and
  invalid enums return **400** with the `{ "error": { "code", "message" } }`
  envelope. Clients distinguish errors by `code` (`bad_request`, `not_found`,
  `conflict`, `internal_error`), not by parsing messages.
- Validate and trim input with helpers in `src/models/mod.rs`; keep limits
  (`MAX_*`) there. Positions are `f64` and must be finite; ordering math lives
  only in `src/domain/positioning.rs` (and its documented frontend mirror).
- Timestamps are RFC 3339 UTC strings with milliseconds (`routes::now_utc`).
  IDs are UUID v4 strings. Card codes are `{key_prefix}-{n}` per board and are
  never reused after deletion.
- Demo seed (`src/seed.rs`) must stay idempotent and deterministic for E2E.
- Internal errors are logged with `tracing`; never leak database details to
  clients.

## 4. Frontend rules (`frontend/`)

- **Svelte 5 Runes only**: `$state`, `$derived`, `$derived.by`, `$effect`,
  `$props`, `$bindable`. **No legacy syntax**: no `$:`, no `export let`, no
  `on:click` directives, no `class:` directives (use `class={{ ... }}`), no
  `<slot>`. No SvelteKit/SSR — pure Vite SPA.
- Strict TypeScript (`svelte-check` must end with **0 errors and 0 warnings**).
  Use `import type` for types (`verbatimModuleSyntax`).
- All HTTP goes through `src/lib/api/client.ts`; types mirror the OpenAPI
  contract in `src/lib/api/types.ts`. Update both when the API changes.
- **Keyboard rules live in `src/lib/keyboard/shortcuts.ts`.** `resolveShortcut`
  and the focus-grid helpers stay pure and unit-tested. Global shortcuts are
  ignored inside `<input>`, `<textarea>`, `<select>` and
  `[contenteditable="true"]` — except `Esc`, which always closes the topmost
  layer. `Ctrl+K`/`Cmd+K` toggles the command palette and is handled before the
  resolver only so the palette can also be closed from its own input; every
  other layer keeps it blocked.
- Focus and layers: when a layer opens (card modal, palette, help, inline
  quick-create) focus moves into it and Tab is trapped; when it closes, focus
  returns to the active card/column (`data-focused="true"` +
  `scrollIntoView`). Mutating shortcuts must not auto-repeat.
- Accessibility is non-negotiable: semantic buttons, `aria-label` on icon
  buttons, `role="dialog"` + `aria-modal="true"` + `tabindex="-1"` on modals,
  `role="status"`/`aria-live` for toasts and WIP warnings, visible
  `:focus-visible` styles and a keyboard focus ring that is clearly distinct
  from hover.
- **Touch targets are at least 44px** (`--tap`) on touch/mobile viewports;
  inputs use 16px font on mobile to avoid zoom. Every mouse/keyboard action has
  a touch path (card `←`/`→` buttons, column selector in the card modal).
- **Shortcut discoverability:** every keyboard shortcut must be listed in
  `ShortcutCheatsheet.svelte` (the always-available "colinha" in the board
  footer, 11 items, collapsible with `localStorage` key
  `kb-cheatsheet-collapsed`) and in `ShortcutHelpModal.svelte`. When a shortcut
  or a basic flow changes, update the six steps of `TutorialOverlay.svelte`
  too. The cheatsheet is **not** a layer and must never cover cards.
- **Guided tutorial:** a layer (`tutorialOpen` in `layerOpen` /
  `closeTopLayer`) with a spotlight over a real element, dialog on the opposite
  half of the window, `→`/`←`/`Enter` navigation, Tab trap, `Esc` closes and
  restores focus. It auto-opens once per browser on the first board visit
  (`localStorage` key `kb-tutorial-v1 = 'done'` when closed/skipped); when
  `localStorage` is unavailable it never auto-opens. Keep
  `data-testid="tutorial*"` hooks stable for E2E.
- No heavy UI component libraries or CSS frameworks. Styles live in
  `src/app.css` using the CSS custom properties from `docs/design-system.md`
  (dark-first, light via `data-theme="light"`).
- UI copy is **Portuguese (pt-BR)**; code identifiers, API fields and comments
  are **English**. Keep `data-testid` attributes stable — E2E depends on them.
- Optimistic updates (card move/reorder) must snapshot state and roll back
  with a toast on API failure, and must never overwrite a newer optimistic
  position with a stale response.
- Board mutations update `currentBoard` in place, keep columns/cards sorted by
  `position`, and keep `focused` pointing at an existing column/card.

## 5. Testing rules

- Backend unit tests: `cargo test --lib` (positioning math, prefix derivation).
- Backend integration tests (`backend/tests/api_integration.rs`): real Axum
  router + real temporary SQLite file with migrations; cover happy paths,
  validation, 404s, cascades, OpenAPI document and Scalar HTML. Do not mock
  the database.
- Frontend unit tests (`frontend/src/__tests__/`): Vitest, pure logic
  (shortcut resolution, editable-target detection, focus clamping).
- E2E (`e2e/tests/board.spec.ts`): Playwright Chromium, serial, against a
  freshly seeded `data/demo.db`; must cover keyboard flows, mouse drag & drop,
  a mobile touch viewport (390×844) with persistence checks after reload, and
  the cheat sheet + guided tutorial. Each test has a fresh browser context, so
  the tutorial auto-opens on the first board visit: the shared `openDemoBoard`
  helper dismisses it (`tutorial-skip`); tests that exercise the tutorial open
  the board themselves.
- Never weaken or delete a test to make a change pass; change the spec first
  if behaviour intentionally changes.

## 6. Standard commands (run from the repository root)

| Command | What it does |
|---------|--------------|
| `make setup` | Create `./data`, install frontend/e2e npm deps, install Playwright Chromium |
| `make dev` | Foreground: backend (`127.0.0.1:3100`) + Vite (`127.0.0.1:5174`); `Ctrl+C` stops both |
| `make up` / `make down` | Start detached in the background / stop what make started (verified PIDs only) |
| `make status` | Show registered instances and whether the ports are free |
| `make demo-up` | Down + wipe local DBs + start detached with a fresh seeded demo board |
| `make demo-reset` | Down + wipe local DBs/logs (clean slate for debugging) |
| `make dev-back` / `make dev-front` | Run one side only |
| `make test` | `test-unit` + `test-integration` |
| `make test-e2e` | Fresh seeded DB, backend + frontend, Playwright, cleanup via `trap` |
| `make demo` | `make test-e2e` + manual exploration URLs |
| `make lint` | `cargo fmt --check`, `cargo clippy -D warnings`, `svelte-check` |
| `make build` | `frontend/dist` + release binary `backend/target/release/kb-backend` |

- Default ports are `3100` (API) and `5174` (Vite) — deliberately away from
  3000/5173, which other local projects often use. They are overridable:
  `make dev PORT=3200 FRONTEND_PORT=5180` (also works for `up`, `down`,
  `status`, `demo-up`, `test-e2e`, `demo`).
- Server lifecycle lives in `scripts/dev-stack.sh`. PIDs are stored in
  `data/run/*.pid`; `make down` only signals a PID whose command line **and**
  working directory prove it belongs to this repository (for old instances
  without pid files it checks the listener on our port the same way).
- **Never kill or disturb processes you did not start.** If a port is busy,
  `make dev`/`up`/`demo-up`/`test-e2e` fail with a clear message and change
  nothing: stop the KeyBoard with `make down`, or pick free ports via
  `PORT`/`FRONTEND_PORT`. `make test-e2e`/`demo` must own their servers and a
  fresh DB, so they refuse to run while anything is listening on those ports.
- `make up`/`demo-up` log to `data/run/backend.log` and
  `data/run/frontend.log`; `data/` is gitignored.
- `SEED_DEMO=true make dev` seeds the demo board idempotently.
- Linux first-time browser setup may need system libraries (Ubuntu 24.04):
  `sudo apt-get install -y libnss3 libnspr4 libasound2t64`; in CI the step
  `npx playwright install --with-deps chromium` handles this.
- Never commit `.env`, `data/`, `node_modules/`, build output or secrets on
  any branch.

## 7. Git workflow — branches + pull requests (mandatory)

`main` is the integration branch and is updated **only through pull requests**.
Direct pushes to `main` are forbidden for humans' agents and for CI scripts.

- **Never commit or push directly to `main`.** Before committing, check
  `git branch --show-current`; it must not print `main`.
- **Start every task from a fresh branch off `main`:**
  ```bash
  git switch main && git pull --ff-only
  git switch -c feat/<short-slug>     # or fix/…, docs/…, chore/…, test/…
  ```
  One branch per task/spec; keep PRs focused and reasonably small.
- **Agents may push the feature branch** to `origin`
  (`git push -u origin <branch>`). Agents must **never** push to `main`, never
  force-push, never merge or close PRs. The owner reviews and merges on GitHub.
- **Send the owner the PR link** right after pushing:
  `https://github.com/igorsantana76/kb-first-boardapp/pull/new/<branch>`
  (or the compare URL `.../compare/main...<branch>?expand=1`). Fill the PR body
  from `.github/pull_request_template.md` and link the spec.
- **CI runs on every pull request** (`.github/workflows/ci.yml`: `backend`,
  `frontend`, `e2e`). A PR is only mergeable with all three jobs green; the
  tag-gated `release` job is the template for CD. Never merge with red CI.
- **Before pushing:** run `make lint` and `make test`; for user-visible changes
  also `make demo` (or `make test-e2e`). Report the results in the PR/commit.
- **After the PR is merged** (owner side):
  `git switch main && git pull --ff-only`, then `git branch -d <branch>`.

## 8. Definition of Done

- [ ] Spec created/updated in `docs/specs/NNN-*.md` (status reflects reality).
- [ ] `docs/ubiquitous-language.md` and `README.md` updated when terms, shortcuts or commands change.
- [ ] Migration added (never edited) when the schema changes.
- [ ] OpenAPI annotations updated; `/openapi.json` is valid OpenAPI 3.1 and lists every route/schema.
- [ ] Backend: no `unwrap`/`expect` in handlers, parameterized SQL, error envelope on every failure path.
- [ ] Frontend: Runes only, strict TS, a11y (focus trap, restoration, ARIA, `data-focused`), 44px touch targets, Portuguese UI copy.
- [ ] Shortcuts/UX changes reflected in the cheat sheet, help modal and tutorial steps; new layers wired into `layerOpen`, `closeTopLayer` and focus restoration.
- [ ] Unit + integration + E2E tests added/updated and passing.
- [ ] `make lint`, `make test` and `make test-e2e` (or `make demo`) green.
- [ ] Work is on a feature branch (not `main`), pushed to `origin`, with the PR
      link sent to the owner; CI green on the PR.
- [ ] No secrets, local databases or generated artifacts staged.
