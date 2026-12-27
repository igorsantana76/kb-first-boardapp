# KeyBoard

> **Kanban e Scrum enxutos, com o teclado em primeiro lugar — e paridade total para mouse e toque.**

O **KeyBoard** é uma aplicação web de boards (estilo Kanban/Scrum) feita para quem vive no teclado, mas que não abre mão do mouse nem do celular. Você navega entre colunas e cards com `h/j/k/l` ou setas, move cards com `Shift+h/l`, cria um card com `c`, abre a paleta de comandos com `Ctrl+K`/`Cmd+K` — e faz exatamente as mesmas coisas arrastando, clicando ou tocando na tela.

Por baixo, um backend **Rust** minúsculo (Axum + SQLite em modo WAL) e um frontend **Svelte 5** (Runes) sem framework pesado. A API é documentada automaticamente com **OpenAPI 3.1** e uma interface interativa **Scalar**. Todo o desenvolvimento segue **Spec-Driven Development (SDD)**: nenhuma rota ou tabela nasce sem spec.

![Rust](https://img.shields.io/badge/Rust-stable-orange?logo=rust)
![Axum](https://img.shields.io/badge/Axum-0.8-blue)
![SQLite](https://img.shields.io/badge/SQLite-WAL-003b57?logo=sqlite)
![Svelte](https://img.shields.io/badge/Svelte-5%20Runes-ff3e00?logo=svelte)
![TypeScript](https://img.shields.io/badge/TypeScript-strict-3178c6?logo=typescript)
![Playwright](https://img.shields.io/badge/Playwright-E2E-2ead33?logo=playwright)
![License](https://img.shields.io/badge/license-MIT-green)

---

## ✨ Destaques

- **Teclado primeiro de verdade:** foco em grade (colunas × cards), atalhos de navegação, movimentação e reordenação, criação rápida inline com `c`, paleta de comandos e ajuda de atalhos com `?`.
- **Paridade mouse + toque:** arrastar e soltar com o mouse, botões `←`/`→` em cada card, seletor de coluna dentro do modal do card, áreas de toque de no mínimo **44px**, colunas com scroll horizontal e *scroll snap* no celular.
- **Foco que nunca se perde:** todo modal/paleta prende o `Tab`, e `Esc` fecha a camada mais alta devolvendo o foco ao card ativo. O card focado tem um anel de foco (`data-focused="true"`) visualmente distinto do hover.
- **Backend minúsculo:** Rust + Axum + SQLx/SQLite (WAL, `foreign_keys = ON`, `busy_timeout = 5000ms`). Um arquivo SQLite, nenhum servidor de banco de dados.
- **Contrato vivo:** cada rota é anotada com Utoipa; `/openapi.json` (OpenAPI 3.1) e `/scalar` são gerados a partir do próprio código e verificados por testes de integração.
- **Movimentação otimista:** mover/reordenar cards atualiza a tela na hora via `POST /api/cards/{id}/move` e faz *rollback* com aviso se a API falhar.
- **Qualidade automatizada:** testes unitários em Rust e Vitest, testes de integração contra SQLite real, E2E em Playwright (teclado, mouse e toque) e CI no GitHub Actions.
- **SDD:** cada fatia vertical nasce de uma spec em [`docs/specs/`](docs/specs).

---

## 🧱 Stack

| Camada | Tecnologias |
|--------|-------------|
| **Backend** | Rust (stable), Axum 0.8, Tokio, SQLx 0.9 (SQLite), Tower-HTTP (CORS + tracing), Utoipa 6 + utoipa-axum + utoipa-scalar, Serde, UUID v4, Chrono |
| **Banco** | SQLite em modo WAL, migrações embutidas no binário (SQLx `migrate!`), posições fracionárias `REAL` |
| **Frontend** | Svelte 5 (somente Runes), Vite 8, TypeScript estrito, CSS puro com design tokens (tema escuro por padrão + claro opcional) |
| **Testes** | `cargo test` (unitários + integração com SQLite real), Vitest, Playwright (Chromium) |
| **Docs da API** | OpenAPI 3.1 em `/openapi.json` e Scalar em `/scalar` |
| **DevEx** | Makefile, GitHub Actions (backend, frontend, e2e, release por tag) |

---

## 🗂️ Estrutura do monorepo

```text
.
├── .github/
│   └── workflows/
│       └── ci.yml                     # CI: backend, frontend, e2e + release por tag
├── .env.example                       # variáveis de ambiente documentadas
├── AGENTS.md                          # contrato de arquitetura e regras para agentes
├── CLAUDE.md                          # atalho curto para AGENTS.md + comandos
├── Makefile                           # setup, dev, up, down, status, demo-up, demo-reset, test, demo, lint, build
├── scripts/
│   └── dev-stack.sh                   # ciclo de vida dos servidores (dev/up/down/e2e/reset), com PIDs verificados
├── README.md                          # este arquivo
├── docs/
│   ├── architecture.md                # arquitetura, SQLite/WAL, foco, paridade, rust-embed
│   ├── design-system.md               # tokens, tipografia, espaçamento, foco, toque
│   ├── ubiquitous-language.md         # glossário EN ↔ PT
│   ├── adr/
│   │   └── 0001-stack-rust-sqlite-svelte5.md
│   └── specs/
│       ├── 000-template.md            # modelo para novas specs
│       └── 001-boards-columns-cards-mvp.md   # fatia vertical 001 (implementada)
├── backend/
│   ├── Cargo.toml
│   ├── migrations/0001_init.sql       # boards, columns, cards, índices, CHECK
│   ├── src/
│   │   ├── main.rs / lib.rs           # binário + biblioteca compartilhada com testes
│   │   ├── config.rs / db.rs / error.rs / seed.rs
│   │   ├── domain/positioning.rs      # posições fracionárias + testes unitários
│   │   ├── models/                    # Board, Column, Card e payloads (Utoipa ToSchema)
│   │   └── routes/                    # health, boards, columns, cards, OpenAPI/Scalar
│   └── tests/api_integration.rs       # testes de integração com SQLite real
├── frontend/
│   ├── package.json / vite.config.ts / tsconfig.json / svelte.config.js / index.html
│   └── src/
│       ├── main.ts / app.css / App.svelte
│       ├── lib/api/                   # client.ts (único lugar com fetch) + types.ts
│       ├── lib/keyboard/shortcuts.ts  # motor de atalhos e foco (funções puras)
│       ├── lib/components/            # BoardView, Column, CardItem, CardModal, CommandPalette, ShortcutHelpModal, ShortcutCheatsheet, TutorialOverlay
│       └── __tests__/shortcuts.test.ts
└── e2e/
    ├── package.json / playwright.config.ts
    └── tests/board.spec.ts            # teclado, mouse (drag & drop) e toque (390×844)
```

---

## ✅ Pré-requisitos

- **Rust stable** instalado via [rustup](https://rustup.rs) com `rustfmt` e `clippy`:
  ```bash
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
  rustup component add rustfmt clippy
  ```
  Reinicie o terminal (ou rode `source "$HOME/.cargo/env"`) para o `cargo` ficar disponível. O Makefile já adiciona `~/.cargo/bin` ao `PATH` por conta própria.
- **Node.js 22 ou mais recente** (com `npm`). Verifique com `node --version`.
- **make**, **git** e **curl**.
- **Bibliotecas do Chromium** (Linux/WSL, Ubuntu 24.04): se o Playwright reclamar de bibliotecas faltando (ex.: `libnss3.so`, `libnspr4.so`, `libasound.so.2`), rode uma vez no terminal:
  ```bash
  sudo apt-get update && sudo apt-get install -y libnss3 libnspr4 libasound2t64
  ```
  (alternativa, de dentro da pasta `e2e/`: `sudo npx playwright install-deps chromium`). No CI isso é feito pelo passo `npx playwright install --with-deps chromium`.
- **Portas livres:** a API usa `127.0.0.1:3100` e o Vite usa `127.0.0.1:5174` por padrão (escolhidas para não conflitar com outros projetos que costumam usar 3000/5173). Se estiverem ocupadas, use `PORT` e `FRONTEND_PORT` (veja abaixo) — nada é derrubado.

---

## 🚀 Começando

Na raiz do repositório:

```bash
# 1) Uma única vez: cria ./data, instala dependências do frontend/e2e e o Chromium
make setup

# 2a) Sobe em segundo plano com um banco novo e o board de demonstração "KeyBoard MVP"
make demo-up

# ou 2b) Sobe em primeiro plano (o terminal fica ocupado; Ctrl+C para parar)
SEED_DEMO=true make dev
```

Depois abra no navegador:

- **Aplicação:** <http://127.0.0.1:5174>
- **API docs (Scalar):** <http://127.0.0.1:3100/scalar>
- **OpenAPI 3.1:** <http://127.0.0.1:3100/openapi.json>

No `make dev` (primeiro plano), pare com `Ctrl+C` no próprio terminal (os dois servidores são encerrados juntos). No `make demo-up`/`make up` (segundo plano), pare com `make down` em qualquer terminal.

### Ciclo de vida dos servidores

| Situação | Comando |
|----------|---------|
| Subir para testar com dados de demonstração novos (segundo plano) | `make demo-up` |
| Ver o que está rodando e o estado das portas | `make status` |
| Parar o KeyBoard (iniciado por `make dev`, `make up`, `make demo-up` ou `make test-e2e`) | `make down` |
| Parar e apagar bancos/logs locais (ambiente limpo para depurar) | `make demo-reset` |
| Subir em primeiro plano (Ctrl+C para parar) | `SEED_DEMO=true make dev` |
| Rodar a suíte E2E com banco novo (exige portas livres) | `make demo` |

Regras de segurança (implementadas em `scripts/dev-stack.sh`):

- **Se a porta já estiver em uso, o comando falha com uma mensagem clara e não altera nada.** Nada é derrubado à força. Se for o KeyBoard rodando, rode `make down`; se for outro programa, pare-o ou use outras portas.
- **`make down` só encerra processos do KeyBoard deste repositório**: usa os PIDs salvos em `data/run/*.pid` (e, para instâncias antigas sem pid, o processo escutando na porta) sempre conferindo linha de comando e diretório de trabalho. Outros projetos na mesma máquina nunca são tocados.
- `make test-e2e`/`make demo` precisam subir os próprios servidores com um banco novo; se algo já estiver rodando nas portas, eles recusam e pedem `make down` antes.
- Portas ocupadas por outro projeto? Use portas livres — o Vite, os scripts e o Playwright acompanham automaticamente:
  ```bash
  make demo-up PORT=3200 FRONTEND_PORT=5180   # app: http://127.0.0.1:5180 | API: http://127.0.0.1:3200
  make demo PORT=3200 FRONTEND_PORT=5180
  ```
- `make demo-reset` para o KeyBoard e apaga `data/*.db*` e `data/run/*.log`; depois é só rodar `make demo-up` (ou `make dev`) de novo.

Sem `SEED_DEMO=true`, o banco começa vazio: use a tela inicial para criar um board (com ou sem as colunas padrão `Backlog`, `To Do`, `In Progress`, `Done`).

> O seed é **idempotente**: rodar `SEED_DEMO=true make dev` de novo não duplica o board. O banco de desenvolvimento fica em `./data/dev.db`; apague esse arquivo (e os `-wal`/`-shm`) para começar do zero.

---

## 🛠️ Comandos do Makefile

Todos os comandos rodam na raiz do repositório. `SEED_DEMO`, `PORT` e `FRONTEND_PORT` podem ser passados na linha de comando ou pelo ambiente (ex.: `SEED_DEMO=true make dev`). Se `PORT`/`FRONTEND_PORT` forem trocados, as URLs e o proxy do Vite se ajustam sozinhos.

| Comando | O que faz |
|---------|-----------|
| `make setup` | Cria `./data`, instala as dependências npm de `frontend/` e `e2e/` e baixa o Chromium do Playwright |
| `make dev` | Sobe backend (`127.0.0.1:3100`) e frontend Vite (`127.0.0.1:5174`) em primeiro plano; `Ctrl+C` encerra os dois. Se a porta estiver em uso, falha sem alterar nada |
| `make up` | Sobe o KeyBoard em segundo plano (libera o terminal) e imprime as URLs; logs em `data/run/`; pare com `make down` |
| `make down` | Para o KeyBoard iniciado por `make dev/up/demo-up/test-e2e` (PIDs verificados; nunca toca em outros processos) |
| `make status` | Mostra instâncias registradas e se as portas `PORT`/`FRONTEND_PORT` estão livres |
| `make demo-up` | Derruba o KeyBoard, zera os bancos locais e sobe em segundo plano com `SEED_DEMO=true` e banco novo (`data/dev.db` recém-semeado) |
| `make demo-reset` | Para o KeyBoard e apaga bancos e logs locais (`data/*.db*`), deixando o ambiente limpo para depurar |
| `make dev-back` | Sobe só o backend Rust em `http://127.0.0.1:3100` usando `./data/dev.db` (`SEED_DEMO=true` opcional) |
| `make dev-front` | Sobe só o Vite em `http://127.0.0.1:5174`, com proxy de `/api`, `/health`, `/openapi.json` e `/scalar` para o backend |
| `make test` | Roda `test-unit` + `test-integration` |
| `make test-unit` | Testes unitários do Rust (`cargo test --lib`) + testes do frontend (Vitest) |
| `make test-integration` | Testes de integração do backend contra um SQLite real e temporário (`cargo test --test '*'`) |
| `make test-e2e` | Recria `./data/demo.db` com `SEED_DEMO=true`, sobe backend + frontend, espera `/health` e o Vite responderem (polling com timeout, verificando a identidade dos serviços), roda o Playwright e derruba tudo com `trap`. Recusa rodar se as portas já estiverem em uso |
| `make demo` | Executa `make test-e2e` e imprime as URLs e dicas para explorar o app manualmente (`make demo-up` ou `SEED_DEMO=true make dev`) |
| `make lint` | `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings` e `svelte-check` (TypeScript estrito + acessibilidade, sem warnings) |
| `make build` | Gera o frontend de produção em `frontend/dist/` e o binário release em `backend/target/release/kb-backend` |
| `make clean` | Para o KeyBoard e remove bancos locais, `frontend/dist`, relatórios do Playwright (preserva `node_modules` e `backend/target`) |

Exemplos úteis:

```bash
make demo-up                                  # zera tudo e sobe com o board demo em segundo plano
make status                                   # confere processos e portas
make down                                     # para o KeyBoard
make demo                                     # E2E completo (portas livres) + instruções
make demo-reset                               # para e apaga bancos/logs (ambiente limpo)
make test-e2e PORT=3200 FRONTEND_PORT=5180    # E2E em portas alternativas
```

---

## 🔌 API e documentação interativa

Com o backend rodando (`make dev` ou `make dev-back`):

| URL | Descrição |
|-----|-----------|
| <http://localhost:3100/scalar> | Interface interativa **Scalar** para explorar e testar a API |
| <http://localhost:3100/openapi.json> | Documento **OpenAPI 3.1** gerado pelo Utoipa |
| <http://localhost:3100/health> | Liveness: `{ "status": "ok" }` |

Durante o desenvolvimento, o Vite também repassa `/scalar`, `/openapi.json`, `/health` e `/api/*` para o backend, então <http://127.0.0.1:5174/scalar> funciona.

### Endpoints da fatia vertical 001

| Método | Rota | Descrição |
|--------|------|-----------|
| `GET` | `/health` | Verifica se a API está no ar |
| `GET` | `/api/boards` | Lista todos os boards |
| `POST` | `/api/boards` | Cria um board (`name`, `key_prefix?`, `with_default_columns?`) e, por padrão, as colunas `Backlog`, `To Do`, `In Progress`, `Done` |
| `GET` | `/api/boards/{board_id}` | Board completo: colunas ordenadas e cards ordenados dentro de cada coluna |
| `POST` | `/api/boards/{board_id}/columns` | Cria uma coluna no fim do board (`name`, `wip_limit?`) |
| `PATCH` | `/api/columns/{column_id}` | Renomeia (`name`), reordena (`position`) e/ou define/remove `wip_limit` (`null` remove) |
| `DELETE` | `/api/columns/{column_id}` | Exclui a coluna (cards são removidos em cascata) |
| `POST` | `/api/columns/{column_id}/cards` | Cria um card no fim da coluna com código sequencial (`KB-1`, `KB-2`, …) e posição fracionária |
| `GET` | `/api/cards/{card_id}` | Obtém um card |
| `PATCH` | `/api/cards/{card_id}` | Atualiza `title`, `description` e/ou `priority` (`low`, `medium`, `high`, `urgent`) |
| `POST` | `/api/cards/{card_id}/move` | Move o card para `target_column_id` na posição `position` (entre colunas do mesmo board ou reordenando na mesma coluna) |
| `DELETE` | `/api/cards/{card_id}` | Exclui um card |

Todos os erros usam o mesmo envelope JSON, com o status HTTP adequado:

```json
{ "error": { "code": "not_found", "message": "Card not found" } }
```

Códigos: `bad_request` (400), `not_found` (404), `conflict` (409) e `internal_error` (500). Payloads inválidos — incluindo prioridade desconhecida — retornam **400**, nunca 422.

---

## ⌨️ Atalhos de teclado

Os atalhos globais são ignorados enquanto você digita em `<input>`, `<textarea>`, `<select>` ou `contenteditable` — com uma exceção: **`Esc` sempre fecha a camada mais alta** (modal, paleta, ajuda ou campo inline) e devolve o foco ao card ativo.

| Tecla | Ação |
|-------|------|
| `h` / `←` | Foca a coluna anterior |
| `l` / `→` | Foca a próxima coluna (o índice da linha é ajustado com *clamp* se a coluna destino tiver menos cards) |
| `j` / `↓` | Foca o próximo card dentro da coluna ativa |
| `k` / `↑` | Foca o card anterior dentro da coluna ativa |
| `Shift+h` / `Shift+l` | Move o card focado para a coluna anterior / seguinte (otimista; faz rollback se a API falhar) |
| `Shift+j` / `Shift+k` | Reordena o card focado para baixo / cima dentro da mesma coluna |
| `c` | Abre o campo de criação rápida na coluna focada — digite o título e pressione `Enter` |
| `Enter` | Abre o modal do card focado (título, descrição, prioridade, coluna e exclusão) |
| `Ctrl+K` / `Cmd+K` | Abre/fecha a paleta de comandos: filtre por título ou código, pule para um card, crie um card ou abra a ajuda |
| `?` | Abre a ajuda de atalhos |
| `Esc` | Fecha modal, paleta, ajuda ou campo inline e restaura o foco no card ativo |

Detalhes de foco e camadas:

- Ao carregar um board, o foco começa no primeiro card da primeira coluna (ou na própria coluna, se ela estiver vazia).
- Dentro de modais e da paleta, `Tab`/`Shift+Tab` ficam presos na camada. `Ctrl+Enter`/`Cmd+Enter` salva o card no modal.
- Segurar uma tecla repete apenas a navegação; ações que alteram dados (`Shift+h/l/j/k`, `c`, `Enter`) nunca repetem sozinhas.
- O card focado recebe `data-focused="true"` com anel azul e barra lateral — diferente do estado de hover.

### Colinha de atalhos e tutorial guiado

- **Colinha de atalhos:** fica no canto inferior direito do board (no rodapé, ao lado de “+ Nova coluna”), sempre à vista, com os **11 comandos** em duas colunas: `h/←`, `l/→`, `k/↑`, `j/↓`, `Shift+h/l`, `Shift+k/j`, `c`, `Enter`, `Ctrl+K`, `?` e `Esc`.
  - O botão `▾`/`▴` recolhe e expande a colinha; a preferência fica salva no navegador (`localStorage`, chave `kb-cheatsheet-collapsed`).
  - No desktop ela começa **expandida**; em telas pequenas (≤ 720px) começa **recolhida** (só a barra compacta no canto).
  - Como fica no fluxo do rodapé, quando expande ela reduz a altura das colunas em vez de cobrir cards.
  - Não é uma camada: os atalhos continuam funcionando normalmente com a colinha aberta.
- **Tutorial guiado:** na **primeira visita a um board**, um tour de **6 passos** abre automaticamente e destaca o elemento real da tela (spotlight) enquanto explica:
  1. **Navegue com o teclado** — o card focado (anel azul) e `h/j/k/l`/setas.
  2. **Mova e reordene cards** — `Shift+h/l` e `Shift+j/k` (com rollback em falha).
  3. **Crie um card em segundos** — `c` + `Enter` (ou “+ Adicionar card”).
  4. **Abra e edite o card** — `Enter`/clique/toque no modal.
  5. **Paleta de comandos** — `Ctrl+K`/`Cmd+K`.
  6. **Colinha e ajuda** — a colinha no canto inferior, `?` e `Esc`.
- **Como usar o tutorial:** `→` ou `Enter` avança, `←` volta, `Tab` fica preso ao cartão, **Pular tutorial** fecha e `Esc` fecha e devolve o foco ao card ativo. O cartão aparece sempre no lado oposto ao elemento destacado (nunca cobre o alvo).
- **Reabrir o tutorial:** botão **▶ Tutorial** na colinha, botão **▶ Tutorial guiado** na ajuda (`?`) ou ação **Abrir tutorial guiado** na paleta (`Ctrl+K`).
- **Quando não abre sozinho:** depois de concluído, pulado ou fechado, o tutorial não abre mais automaticamente neste navegador (chave `kb-tutorial-v1` no `localStorage`). Para rever, use um dos botões acima.

### Mouse e toque

| Ação | Mouse | Toque |
|------|-------|-------|
| Mover card de coluna | Arraste e solte sobre a coluna (soltar na metade de cima/baixo de um card insere antes/depois dele; soltar no fundo da coluna adiciona ao fim) | Seletor **Coluna** dentro do modal do card, ou botões `←`/`→` no card |
| Reordenar na mesma coluna | Arraste e solte entre cards, ou use os botões `←`/`→` para trocar de coluna | Mesmo seletor do modal |
| Criar card | Botão **+ Adicionar card** na coluna (abre o campo inline) | Mesmo botão, com alvo de 44px |
| Editar coluna | Botão ✎ no cabeçalho: renomear, definir/remover limite de WIP e excluir (com confirmação) | Mesmo botão |
| Nova coluna | Botão **+ Nova coluna** no fim do board | Mesmo botão |
| Abrir card | Clique no card | Toque no card |

No celular (largura ≤ 720px ou ponteiro grosso): as colunas viram um carrossel horizontal com *scroll snap*, todos os alvos interativos têm no mínimo **44px**, os campos usam fonte de 16px (evita zoom no iOS) e o modal ocupa a parte inferior da tela.

**Indicador de WIP:** quando a coluna tem `wip_limit`, o cabeçalho mostra `atual/limite` (ex.: `2/3`). Se o limite for ultrapassado, a coluna ganha destaque âmbar com `⚠` e o texto “limite excedido” (`data-wip-exceeded="true"`). O KeyBoard **avisa, mas não bloqueia** a movimentação.

---

## 🧪 Testes

| Camada | Onde | O que cobre |
|--------|------|-------------|
| Unitários Rust | `backend/src/domain/positioning.rs`, `src/models/board.rs` | append/prepend/midpoint, limites de `f64`, exaustão de precisão, derivação de prefixo |
| Integração Rust | `backend/tests/api_integration.rs` | Rotas reais + SQLite temporário: health, `/openapi.json` (paths, schemas, enum de prioridade), `/scalar`, WAL/foreign keys/busy_timeout, CRUD de boards/colunas/cards, códigos sequenciais, movimento e reordenação, cascatas, erros 400/404 e envelope JSON |
| Unitários frontend | `frontend/src/__tests__/shortcuts.test.ts` | Resolução de atalhos, modificadores, `Esc`, bloqueio dentro de inputs/camadas, detecção de alvo editável, clamp da grade de foco |
| E2E Playwright | `e2e/tests/board.spec.ts` | **7 testes:** board demo renderizado; criação com `c` + reload; navegação `h/j/k/l` + setas + `Shift+j/k`; movimento com `Shift+l` + reload; paleta com `Ctrl+K` (filtro por título/código, pular, fechar com `Esc`); viewport mobile 390×844 com toque e seletor de coluna no modal; arrastar e soltar com o mouse + reload; **colinha (11 comandos, recolher/persistir) e tutorial guiado (abertura automática na 1ª visita, avanço por botão/teclas, `Esc` + foco restaurado, reabrir e concluir, ação na paleta)** |

```bash
make lint           # fmt + clippy -D warnings + svelte-check (0 erros, 0 warnings)
make test           # unitários + integração
make test-e2e       # sobe tudo com banco novo, roda Playwright e limpa os processos (recusa se as portas estiverem em uso)
make demo           # test-e2e + instruções para explorar manualmente
make demo-up        # sobe em segundo plano com banco novo + seed; pare com make down
```

---

## 📐 Fluxo SDD (Spec-Driven Development)

1. **Escreva a spec primeiro.** Copie [`docs/specs/000-template.md`](docs/specs/000-template.md) para `docs/specs/NNN-nome.md` e descreva contexto, objetivos, não-objetivos, modelo de dados, contrato da API, UX de teclado/mouse/toque, casos de borda e critérios de aceite. Nada de tabela ou rota “de surpresa”.
2. **Atualize o glossário** em [`docs/ubiquitous-language.md`](docs/ubiquitous-language.md) (inglês no código/API, português na UI/docs).
3. **Migração nova, nunca editada:** mudanças de schema entram em `backend/migrations/NNNN_descricao.sql` (o SQLx valida checksums das migrações já aplicadas).
4. **Backend + OpenAPI juntos:** cada rota alterada atualiza suas anotações `#[utoipa::path]`, então `/openapi.json` e `/scalar` continuam sendo a verdade.
5. **Frontend com Runes:** estado e UI em Svelte 5 (`$state`, `$derived`, `$effect`, `$props`), atalhos centralizados em `src/lib/keyboard/shortcuts.ts`, sem bibliotecas pesadas de UI.
6. **Testes nas três camadas** (unitário, integração, E2E) e `make lint && make test && make test-e2e` verdes.
7. **Definição de pronto** completa em [`AGENTS.md`](AGENTS.md).

Specs atuais:

- [`docs/specs/001-boards-columns-cards-mvp.md`](docs/specs/001-boards-columns-cards-mvp.md) — **Fatia vertical 001 (implementada):** boards, colunas, cards, posições fracionárias, movimento, atalhos, paleta, paridade mouse/toque.
- [`docs/specs/002-keyboard-cheatsheet-and-tutorial.md`](docs/specs/002-keyboard-cheatsheet-and-tutorial.md) — **Fatia 002 (implementada):** colinha de atalhos no canto inferior e tutorial guiado de 6 passos; comandos `make up/down/status/demo-up/demo-reset`.
- Próxima recomendada: `003-sprints-and-backlog.md` — Sprints, backlog ordenado e filtros.

---

## 🔀 Fluxo de contribuição (branch + Pull Request)

A `main` é a branch de integração e **só recebe mudanças por Pull Request** — nada de commit direto nela. O CI roda em cada PR (jobs `backend`, `frontend` e `e2e`); só faça merge com os três verdes. Tags `v*` na `main` disparam o job `release` (template de CD).

1. **Atualize a `main` e crie uma branch** para a sua tarefa (prefixos: `feat/`, `fix/`, `docs/`, `chore/`, `test/`):
   ```bash
   git switch main
   git pull --ff-only
   git switch -c feat/minha-alteracao
   ```
2. **Implemente seguindo a SDD** (spec primeiro em `docs/specs/`), rode `make lint`, `make test` e, para mudanças visíveis, `make demo` (ou `make test-e2e`).
3. **Commit e push da branch**:
   ```bash
   git add -A
   git commit -m "feat: descreva a mudança"
   git push -u origin feat/minha-alteracao
   ```
4. **Abra o Pull Request para `main`** no GitHub. O link aparece no terminal após o push (`Create a pull request for 'feat/...'`) ou pode ser montado assim:
   `https://github.com/igorsantana76/kb-first-boardapp/pull/new/feat/minha-alteracao`
   O corpo do PR segue o template `.github/pull_request_template.md` com o checklist da Definição de Pronto.
5. **Aguarde o CI no PR** e faça o merge só com `backend`, `frontend` e `e2e` verdes.
6. **Depois do merge**, atualize a `main` local e apague a branch:
   ```bash
   git switch main
   git pull --ff-only
   git branch -d feat/minha-alteracao
   ```

Regras para agentes de IA (detalhadas em [`AGENTS.md`](AGENTS.md)): nunca fazem commit/push na `main`; trabalham em branch, **podem fazer push da branch** e enviam o link do PR para o dono abrir; não fazem merge nem force-push.

---

## 📚 Documentação

- [`docs/architecture.md`](docs/architecture.md) — arquitetura do monorepo, SQLite/WAL e concorrência, fluxo do contrato OpenAPI/Scalar, grade de foco, paridade mouse/toque e caminho para binário único com `rust-embed`.
- [`docs/design-system.md`](docs/design-system.md) — tokens de cor (escuro primeiro + claro), tipografia, grid de espaçamento, badges de prioridade, estados de WIP, anel de foco e tamanhos mínimos de toque.
- [`docs/ubiquitous-language.md`](docs/ubiquitous-language.md) — glossário bilíngue EN/PT dos termos do domínio.
- [`docs/adr/0001-stack-rust-sqlite-svelte5.md`](docs/adr/0001-stack-rust-sqlite-svelte5.md) — por que Rust/Axum/SQLite/Svelte 5/Scalar/Playwright.
- [`docs/specs/001-boards-columns-cards-mvp.md`](docs/specs/001-boards-columns-cards-mvp.md) — especificação completa da fatia vertical 001.
- [`docs/specs/002-keyboard-cheatsheet-and-tutorial.md`](docs/specs/002-keyboard-cheatsheet-and-tutorial.md) — especificação da colinha de atalhos e do tutorial guiado.
- [`AGENTS.md`](AGENTS.md) — contrato de arquitetura e regras para agentes e contribuidores.

---

## ⚙️ Variáveis de ambiente

Veja [`.env.example`](.env.example). O Makefile repassa as variáveis abaixo para os processos; valores passados na linha de comando ou no ambiente têm prioridade.

| Variável | Padrão | Usada por | Descrição |
|----------|--------|-----------|-----------|
| `DATABASE_URL` | `sqlite://./data/dev.db` | backend | URL do SQLite (relativa à raiz do repo quando rodado pelo Makefile) |
| `HOST` | `127.0.0.1` | backend | Interface de escuta |
| `PORT` | `3100` | backend / Makefile | Porta da API |
| `FRONTEND_PORT` | `5174` | Makefile / Vite | Porta do servidor de desenvolvimento |
| `SEED_DEMO` | `false` | backend / Makefile | `true`/`1`/`yes` cria o board “KeyBoard MVP” (prefixo `KB`) se ainda não existir |
| `CORS_ORIGINS` | `http://localhost:5174,http://127.0.0.1:5174` | backend | Origens permitidas (separadas por vírgula) |
| `RUST_LOG` | `kb_backend=info,tower_http=info` | backend | Filtro de logs (`tracing`) |
| `VITE_API_BASE_URL` | vazio | frontend | URL da API quando o SPA é servido separado do backend (no dev o proxy do Vite cuida disso) |
| `DATA_DIR` | `data` | `scripts/dev-stack.sh` | Pasta dos bancos, logs e PIDs (`run/`); usada pelos comandos de ciclo de vida |

---

## 🗺️ Próximos passos

- **`003-sprints-and-backlog.md`:** Sprints, backlog ordenado entre colunas, filtros e busca rápida.
- Rebalanceamento automático de posições quando a precisão de `f64` se esgotar (hoje a operação é abortada com aviso).
- `rust-embed` para embutir `frontend/dist` no binário e servir o app inteiro em um único executável (o template de release no CI já prepara os artefatos).
- Exportação CSV, desfazer (`Ctrl+Z`) e histórico de atividade.

---

## 📄 Licença

MIT — veja [`LICENSE`](LICENSE).
