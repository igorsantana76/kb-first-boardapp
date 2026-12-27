# Spec 001 — Boards, colunas e cards (fatia vertical MVP)

| Campo | Valor |
|-------|-------|
| **Spec** | `001-boards-columns-cards-mvp` |
| **Status** | Implementada |
| **Data** | 2026-12-27 |
| **Autor(es)** | Arquitetura do KeyBoard |
| **Relacionados** | [ADR 0001](../adr/0001-stack-rust-sqlite-svelte5.md), [Arquitetura](../architecture.md), [Design system](../design-system.md), [Glossário](../ubiquitous-language.md) |

## 1. Contexto

O KeyBoard nasce com uma promessa: ser um board de Kanban/Scrum **gostoso de
usar só com o teclado**, sem abandonar quem prefere mouse ou celular. A
primeira fatia vertical precisa provar isso de ponta a ponta — banco, API
documentada, interface, atalhos, testes e documentação — com o mínimo de
conceitos necessários para trabalhar: **boards**, **colunas** e **cards**.

Não existe autenticação, multiusuário, sprints nem banco externo nesta fatia.
O objetivo é ter uma base sólida, leve (um binário Rust + um arquivo SQLite) e
fácil de estender nas próximas specs (`002-sprints-and-backlog.md` em diante).

## 2. Objetivos

- [x] CRUD de boards, colunas e cards via API REST em Rust (Axum + SQLx/SQLite).
- [x] Persistência em SQLite com WAL, chaves estrangeiras e migração embutida.
- [x] Código de card sequencial e legível por board (`KB-1`, `KB-2`, …), único e
      nunca reutilizado.
- [x] Ordenação fracionária de colunas e cards (append, prepend, midpoint) sem
      reescrever linhas vizinhas.
- [x] Mover card entre colunas e reordenar na mesma coluna com uma única rota
      (`POST /api/cards/{id}/move`).
- [x] Documento OpenAPI 3.1 em `/openapi.json` e UI Scalar em `/scalar`,
      gerados das anotações dos handlers.
- [x] SPA em Svelte 5 (Runes) com foco em grade `h/j/k/l`, setas, `Shift+h/l`,
      `Shift+j/k`, `c`, `Enter`, `Ctrl+K`/`Cmd+K`, `?` e `Esc`.
- [x] Paridade de mouse (arrastar e soltar, botões, cliques) e toque (alvos de
      44px, scroll horizontal com snap, seletor de coluna no modal).
- [x] Atualização otimista de movimento/reordenação com rollback em falha.
- [x] Indicador visual de limite de WIP excedido.
- [x] Seed de demonstração idempotente via `SEED_DEMO=true`.
- [x] Testes unitários (Rust + Vitest), de integração (SQLite real) e E2E
      (Playwright: teclado, mouse e toque) + CI no GitHub Actions.

## 3. Não-objetivos

- Sprints, backlog ordenado entre colunas, épicos, etiquetas e filtros
  (próxima spec: `002-sprints-and-backlog.md`).
- Autenticação, autorização, múltiplos usuários e tempo real (WebSocket/SSE).
- Rebalanceamento automático de posições quando a precisão de `f64` se esgota.
- Desfazer/refazer (`Ctrl+Z`), histórico de atividade e lixeira.
- Anexos, comentários, checklists, prazos e responsáveis nos cards.
- Servir o SPA pelo binário Rust (`rust-embed`) — o build gera dois artefatos e
  o dev usa Vite com proxy.
- Arrastar e soltar com toque (HTML5 DnD não funciona no toque; a paridade vem
  de controles explícitos).
- Exportação CSV, i18n multi-idioma (a UI é pt-BR) e busca em descrição.

## 4. Modelo de dados

Migração: `backend/migrations/0001_init.sql` (embutida com
`sqlx::migrate!("./migrations")`). Timestamps são strings RFC 3339 em UTC com
milissegundos; IDs são UUID v4 em texto.

```sql
CREATE TABLE boards (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    key_prefix TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE columns (
    id TEXT PRIMARY KEY,
    board_id TEXT NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    position REAL NOT NULL,
    wip_limit INTEGER NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX idx_columns_board_position ON columns(board_id, position);

CREATE TABLE cards (
    id TEXT PRIMARY KEY,
    board_id TEXT NOT NULL REFERENCES boards(id) ON DELETE CASCADE,
    column_id TEXT NOT NULL REFERENCES columns(id) ON DELETE CASCADE,
    code TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    priority TEXT NOT NULL DEFAULT 'medium'
        CHECK (priority IN ('low', 'medium', 'high', 'urgent')),
    position REAL NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX idx_cards_column_position ON cards(column_id, position);
CREATE INDEX idx_cards_board_id ON cards(board_id);
```

### Conexão e pragmas (`backend/src/db.rs`)

- `journal_mode = WAL`, `foreign_keys = ON`, `busy_timeout = 5000ms`,
  `synchronous = NORMAL`, `create_if_missing = true`; diretório pai criado
  automaticamente.
- Pool com até 8 conexões, timeout de aquisição de 5s.
- Transações de escrita usam `BEGIN IMMEDIATE` (`pool.begin_with`).
- `DATABASE_URL` padrão: `sqlite://./data/dev.db` (relativo à raiz do repo).

### Validação de campos

| Campo | Regra | Erro (400 `bad_request`) |
|-------|-------|--------------------------|
| `name` (board/coluna) | trim; 1–120 caracteres | “must not be empty” / “must be at most 120 characters” |
| `title` (card) | trim; 1–200 caracteres | idem |
| `description` | trim; até 10 000 caracteres; padrão `""` | “must be at most 10000 characters” |
| `key_prefix` | opcional; ao informar: trim + maiúsculas, 2–6 caracteres ASCII alfanuméricos | “key_prefix must contain 2 to 6 alphanumeric characters” |
| `key_prefix` derivado | até 3 primeiros caracteres ASCII alfanuméricos do nome em maiúsculas; se sobrarem menos de 2, usa `KB` | — |
| `priority` | `low`, `medium`, `high`, `urgent`; padrão `medium` | payload inválido → 400 |
| `wip_limit` | inteiro entre 1 e 999; `null` remove | “wip_limit must be between 1 and 999” |
| `position` | número finito (`f64`) | “position must be a finite number” / payload inválido → 400 |

O `CHECK` de `priority` também protege a tabela contra escritas diretas
inválidas (verificado no teste de integração).

### Posições fracionárias (`backend/src/domain/positioning.rs`)

| Situação | Resultado |
|----------|-----------|
| lista vazia | `STEP = 1000` |
| acrescentar (`append_position`) | `último + 1000` |
| preceder (`prepend_position`) | `primeiro − 1000` |
| entre dois vizinhos (`midpoint`) | `a + (b − a) / 2` |
| `position_between(before, after)` | combina os três casos acima |

Erros: `NonFinite` (entrada ou resultado não finito), `InvalidBounds`
(`before >= after`), `PrecisionExhausted` (não existe `f64` estritamente entre
os vizinhos, incluindo `f64::MAX`/`f64::MIN`). O frontend espelha as fórmulas
em `computePosition` (`App.svelte`); se o ponto médio não for representável, a
ação é abortada com toast, sem alterar o estado. Não há rebalanceamento nesta
fatia.

### Códigos de card

- Formato `{key_prefix}-{n}`, com `n` começando em 1 e calculado dentro da
  transação de criação como
  `COALESCE(MAX(CAST(substr(code, len(prefixo)+1) AS INTEGER)), 0) + 1` entre os
  cards do board que começam com `{prefixo}-`.
- `cards.code` é `UNIQUE` globalmente. Códigos de cards excluídos **não** são
  reutilizados (o máximo continua sendo o último criado).
- Em conflito de unicidade concorrente, a criação tenta de novo até 5 vezes
  (rollback + nova tentativa); persistindo, retorna `409 conflict`.

### Seed de demonstração (`backend/src/seed.rs`)

Executado no boot somente quando `SEED_DEMO` é `true`/`1`/`yes`; idempotente
(só cria se não existir um board com nome `KeyBoard MVP`, checado dentro de
transação `BEGIN IMMEDIATE`).

- Board: **KeyBoard MVP**, prefixo `KB`.
- Colunas (posições 1000, 2000, 3000, 4000): `Backlog`, `To Do`,
  `In Progress` (`wip_limit = 3`), `Done`.
- Cards (2 por coluna, posições 1000 e 2000 dentro de cada uma):

| Código | Coluna | Título | Prioridade |
|--------|--------|--------|------------|
| `KB-1` | Backlog | Definir atalhos de teclado da Fase 2 | low |
| `KB-2` | Backlog | Pesquisar exportação CSV | low |
| `KB-3` | To Do | Revisar documentação da API no Scalar | medium |
| `KB-4` | To Do | Planejar Sprint 2: metas e backlog | high |
| `KB-5` | In Progress | Escrever testes E2E de arrastar e soltar | high |
| `KB-6` | In Progress | Refinar contraste do tema claro | urgent |
| `KB-7` | Done | Configurar SQLite em modo WAL | medium |
| `KB-8` | Done | Publicar a primeira spec SDD | medium |

O próximo card criado no board demo recebe `KB-9`.

## 5. Contrato da API

Base: `http://127.0.0.1:3100` (sobrescrevível com `PORT`; o Vite usa
`http://127.0.0.1:5174`, sobrescrevível com `FRONTEND_PORT`). Todas as respostas
são JSON UTF-8. Documento OpenAPI 3.1 em `GET /openapi.json`; UI Scalar em
`GET /scalar`; liveness em `GET /health` → `200 { "status": "ok" }`.

### Envelope de erro

```json
{ "error": { "code": "not_found", "message": "Card not found" } }
```

| Status | `code` | Quando |
|--------|--------|--------|
| 400 | `bad_request` | validação, JSON malformado, campo ausente, tipo errado, enum inválido, `Content-Type` ausente, `wip_limit` fora de 1–999, posição não finita, coluna de outro board no move |
| 404 | `not_found` | board, coluna, card ou coluna destino inexistente |
| 409 | `conflict` | conflito de unicidade (ex.: não foi possível alocar código após tentativas) |
| 500 | `internal_error` | falha inesperada (detalhes apenas no log, nunca no corpo) |

### Rotas

| Método | Rota | Sucesso | Erros | Descrição |
|--------|------|---------|-------|-----------|
| `GET` | `/health` | `200 {status:"ok"}` | — | Liveness |
| `GET` | `/openapi.json` | `200` (OpenAPI 3.1) | — | Documento gerado pelo Utoipa |
| `GET` | `/scalar` | `200` HTML | — | Scalar UI |
| `GET` | `/api/boards` | `200 Board[]` | `500` | Boards por `created_at`, `name` |
| `POST` | `/api/boards` | `201 Board` | `400`, `500` | Cria board (+ colunas padrão) |
| `GET` | `/api/boards/{board_id}` | `200 BoardDetail` | `404`, `500` | Board + colunas ordenadas + cards ordenados |
| `POST` | `/api/boards/{board_id}/columns` | `201 Column` | `400`, `404`, `500` | Cria coluna no fim |
| `PATCH` | `/api/columns/{column_id}` | `200 Column` | `400`, `404`, `500` | Renomeia, reordena, define/remove WIP |
| `DELETE` | `/api/columns/{column_id}` | `204` | `404`, `500` | Exclui coluna (cards em cascata) |
| `POST` | `/api/columns/{column_id}/cards` | `201 Card` | `400`, `404`, `409`, `500` | Cria card com código sequencial no fim |
| `GET` | `/api/cards/{card_id}` | `200 Card` | `404`, `500` | Obtém card |
| `PATCH` | `/api/cards/{card_id}` | `200 Card` | `400`, `404`, `500` | Atualiza título, descrição, prioridade |
| `POST` | `/api/cards/{card_id}/move` | `200 Card` | `400`, `404`, `500` | Move/reordena para `target_column_id` em `position` |
| `DELETE` | `/api/cards/{card_id}` | `204` | `404`, `500` | Exclui card |

### Schemas

```jsonc
// Board
{ "id": "uuid", "name": "KeyBoard MVP", "key_prefix": "KB",
  "created_at": "2026-01-15T12:00:00.000Z", "updated_at": "2026-01-15T12:00:00.000Z" }

// Column
{ "id": "uuid", "board_id": "uuid", "name": "In Progress", "position": 3000.0,
  "wip_limit": 3, "created_at": "..." }           // wip_limit pode ser null

// ColumnDetail = Column + "cards": [Card, ...]
// BoardDetail  = Board   + "columns": [ColumnDetail, ...]

// Card
{ "id": "uuid", "board_id": "uuid", "column_id": "uuid", "code": "KB-1",
  "title": "Configurar SQLite em modo WAL", "description": "…",
  "priority": "medium", "position": 1000.0,
  "created_at": "…", "updated_at": "…" }
```

**Regras por rota:**

- `POST /api/boards` — corpo `CreateBoard { name, key_prefix?, with_default_columns? }`.
  `with_default_columns` padrão `true`: cria `Backlog`, `To Do`, `In Progress`,
  `Done` com posições 1000–4000 e `wip_limit = null` na mesma transação.
  Resposta é o `Board` (sem colunas). `201 Created`.
- `GET /api/boards/{id}` — `BoardDetail`; colunas por `position ASC, id ASC`;
  cards por `position ASC, id ASC` dentro de cada coluna. `404 Board not found`.
- `POST /api/boards/{id}/columns` — `CreateColumn { name, wip_limit? }`; posição
  = `max(position) + 1000` (ou 1000 se vazio); `404 Board not found`.
- `PATCH /api/columns/{id}` — `UpdateColumn { name?, position?, wip_limit? }`.
  Campos omitidos não mudam; `wip_limit: null` remove o limite. Corpo `{}` é
  no-op (retorna a coluna sem tocar `boards.updated_at`). `201` não; `200`.
- `DELETE /api/columns/{id}` — `204` sem corpo; cards da coluna somem por
  cascata; `404` se não existir.
- `POST /api/columns/{id}/cards` — `CreateCard { title, description?, priority? }`;
  posição = `max(position na coluna) + 1000`; `code` sequencial do board;
  `404 Column not found`. `201 Created`.
- `PATCH /api/cards/{id}` — `UpdateCard { title?, description?, priority? }`;
  `{}` é no-op; `200` com o card atualizado (`updated_at` novo).
- `POST /api/cards/{id}/move` — `MoveCard { target_column_id, position }`.
  - `404 Card not found` / `404 Target column not found`;
  - `400` se card e coluna destino forem de boards diferentes
    (“Card and target column must belong to the same board”);
  - `400` se `position` não for número finito (inclusive `null`, string ou
    ausente);
  - se `target_column_id` já é a coluna do card e `position` é a posição atual,
    é no-op (`200` com o card);
  - caso contrário atualiza `column_id`, `position` e `updated_at` e retorna o
    card. Não valida colisão de posições: empates são desempatados por `id`.
- `DELETE /api/cards/{id}` — `204`; `404` se não existir.
- Qualquer mutação bem-sucedida em coluna ou card também atualiza
  `boards.updated_at`.

### Documentação viva (Utoipa/Scalar)

- `ApiDoc` registra título, versão (`CARGO_PKG_VERSION`), descrição, tags
  (`health`, `boards`, `columns`, `cards`) e todos os schemas (incluindo
  `ErrorResponse`, `ErrorBody`, `Priority` e `HealthResponse`).
- Cada handler tem `#[utoipa::path(...)]` com `tag`, `operation_id`, `params`,
  `request_body` e todas as respostas (incluindo erros com
  `body = ErrorResponse`).
- O teste `health_openapi_and_scalar_are_served` valida `openapi == "3.1.0"`,
  todos os paths/métodos, os schemas, o enum de `Priority`
  (`["low","medium","high","urgent"]`), a resposta `404` documentada e o HTML do
  `/scalar`.

## 6. UX de teclado, mouse e toque

### 6.1 Atalhos de teclado (globais no board)

| Tecla | Ação | Implementação |
|-------|------|---------------|
| `h` / `ArrowLeft` | foca a coluna anterior | `focus-left` → `moveFocusHorizontal(-1)` |
| `l` / `ArrowRight` | foca a próxima coluna | `focus-right` → `moveFocusHorizontal(1)` |
| `j` / `ArrowDown` | foca o próximo card na coluna | `focus-down` → `moveFocusVertical(1)` |
| `k` / `ArrowUp` | foca o card anterior na coluna | `focus-up` → `moveFocusVertical(-1)` |
| `Shift+h` | move o card focado para a coluna anterior (fim dela) | `move-card-left` → `moveCardByColumnOffset(id, -1)` |
| `Shift+l` | move o card focado para a próxima coluna (fim dela) | `move-card-right` → `moveCardByColumnOffset(id, 1)` |
| `Shift+j` | reordena o card focado uma posição para baixo | `move-card-down` → `reorderFocusedCard(1)` |
| `Shift+k` | reordena o card focado uma posição para cima | `move-card-up` → `reorderFocusedCard(-1)` |
| `c` | abre o campo inline de criação rápida na coluna focada | `create-card` |
| `Enter` | abre o `CardModal` do card focado | `open-card` |
| `Ctrl+K` / `Cmd+K` | abre/fecha a paleta de comandos | `toggle-palette` (tratado antes do resolver para fechar a partir do input) |
| `?` (`Shift+/`) | abre a ajuda de atalhos | `toggle-help` |
| `Esc` | fecha a camada do topo e restaura o foco | `close-layer` |

Regras do resolvedor (`resolveShortcut(input, { editable, layerOpen })`):

1. `Esc`: se `layerOpen` → `close-layer`; senão `null`. Funciona mesmo dentro de
   inputs.
2. Se `editable` ou `layerOpen` → `null` para qualquer outra tecla.
3. `Ctrl`/`Cmd` + `k` sem `Alt`/`Shift` → `toggle-palette`; qualquer outra
   combinação com `Ctrl`/`Cmd`/`Alt` → `null` (atalhos do navegador preservados).
4. `Shift` + `h/l/j/k` → mover/reordenar; `Shift` + `?` → ajuda.
5. Sem modificadores: `h/l/j/k`, setas, `c`, `Enter`, `?`. Letras são
   normalizadas para minúsculas (Caps Lock funciona).

Alvo editável (`isEditableTarget`): `INPUT`, `TEXTAREA`, `SELECT`,
`isContentEditable` ou `[contenteditable]` diferente de `"false"`.

Outras regras:

- `Ctrl+K` só age no board e quando não há modal, ajuda ou criação rápida
  aberta; com a paleta aberta, fecha. `event.defaultPrevented` e
  `event.isComposing` são ignorados.
- Repetição de tecla (`event.repeat`) é ignorada para todas as ações, exceto
  navegação (`focus-*`).
- Ações sem alvo (ex.: `Shift+l` sem card focado, `h` na primeira coluna,
  `Shift+j` no último card) são no-op; mover para além da primeira/última
  coluna mostra um toast informativo.

### 6.2 Grade de foco

- Estado: `focused = { columnId, cardId | null }`; `cardId: null` = cabeçalho da
  coluna (`row = -1`), usado quando a coluna está vazia.
- Foco inicial ao carregar um board: primeiro card da primeira coluna, ou a
  própria coluna se ela estiver vazia; `null` se o board não tem colunas.
- Horizontal (`targetRowForColumn`): coluna destino com `n > 0` cards →
  `min(max(rowAtual, 0), n − 1)`; `n = 0` → `-1`. Ou seja, entrar em coluna
  não vazia sempre pousa em um card, e o índice é suavemente limitado se a
  coluna destino for mais curta.
- Vertical (`rowAfterVerticalMove`): coluna vazia → `-1`; do cabeçalho (`-1`),
  `j` vai para o card 0 e `k` fica no cabeçalho; nos cards,
  `clamp(row + delta, 0, n − 1)`.
- DOM: o card focado tem `data-focused="true"`, `tabindex="0"` no botão
  `.card-main` (demais cards `tabindex="-1"`) e recebe foco real +
  `scrollIntoView({ block: 'nearest', inline: 'nearest' })` por um `$effect`
  quando `focused` muda e não há camada aberta. A coluna focada tem
  `data-focused="true"` na `section`.
- Clicar/focar um card com o mouse atualiza `focused` (o teclado continua de
  onde o mouse parou). Fechar uma camada apenas volta `layerOpen` para `false`,
  e o efeito devolve o foco ao card/coluna ativo.

### 6.3 Camadas (modais, paleta, ajuda, criação rápida)

- `layerOpen = paletteOpen || helpOpen || editingCardId !== null ||
  quickCreateColumnId !== null`. Enquanto aberto, o `body` recebe
  `modal-open` (sem scroll de fundo) e os atalhos globais ficam bloqueados.
- **Criação rápida (`c` ou botão “+ Adicionar card”):** campo inline no rodapé
  da coluna focada, focado automaticamente. `Enter` (ou botão “Adicionar”) cria
  o card via `POST` com prioridade `medium` e descrição vazia; ao concluir, o
  campo fecha, o card entra no fim da coluna e o foco vai para ele. Título
  vazio mostra erro local sem chamar a API. `Esc`/“Cancelar” fecham e devolvem
  o foco. Enquanto aberto, `Enter` no campo é tratado pelo formulário (não pelo
  resolvedor, pois o alvo é editável).
- **CardModal (`Enter` ou clique/toque no card):** diálogo com título,
  descrição, prioridade e coluna, além de “Excluir” (confirmação em dois
  cliques: “Excluir” → “Confirmar exclusão” + “Cancelar”) e “Fechar”. Foco
  inicial no campo de título (texto selecionado). `Tab`/`Shift+Tab` presos ao
  diálogo (`trapTabKey`). `Ctrl+Enter`/`Cmd+Enter` salva. “Salvar” faz
  `PATCH /api/cards/{id}` e fecha no sucesso; erro aparece no modal e no toast.
  Trocar o seletor “Coluna” dispara `POST /move` **na hora** (sem salvar),
  movendo o card para o fim da coluna escolhida; em erro, o seletor volta ao
  valor anterior. Excluir confirma via `DELETE`, fecha o modal e foca o card
  vizinho (ou o cabeçalho da coluna, se a coluna esvaziar).
- **CommandPalette (`Ctrl+K` / `Cmd+K`):** diálogo no topo da tela com input
  focado. Filtra cards por **título ou código** (case-insensitive, substring,
  até 30 resultados), mostrando código, título, coluna e prioridade. Ações:
  “Criar card em ‘{coluna focada}’” (abre a criação rápida nessa coluna) e
  “Abrir ajuda de atalhos”. `↓`/`↑` navegam (com wrap), `Enter` seleciona,
  clique também; a ação “pular para card” fecha a paleta, foca o card e rola
  até ele. Sem resultados mostra mensagem vazia. `Esc` ou `Ctrl+K` fecham e
  restauram o foco. Semântica: input `role="combobox"` (`aria-controls`,
  `aria-activedescendant`), lista `role="listbox"`, itens `role="option"`.
- **ShortcutHelpModal (`?` ou botão “Atalhos”):** lista os atalhos em três
  grupos (Navegação, Cards, Camadas) e dicas de paridade com mouse/toque; foco
  inicial no botão “Fechar”; `Tab` preso; `Esc`/“Fechar”/backdrop fecham.
- Backdrop de qualquer camada é um `<button>` fora da armadilha de foco:
  clicar fora fecha.

### 6.4 Mouse

- Clique no corpo do card abre o `CardModal`; botões `←`/`→` no rodapé do card
  movem para a coluna anterior/seguinte (desabilitados nas pontas).
- **Drag & drop:** cards têm `draggable="true"`. `dragstart` guarda o id em
  `dataTransfer` e em `draggingCardId`; o card arrastado fica com opacidade
  0.45. `dragover` na coluna ou em um card chama `preventDefault` e destaca a
  coluna (`.drag-over`). `drop`:
  - sobre um card (`handleCardDrop`): metade superior → insere antes; metade
    inferior → insere depois (índice bruto = `index` ou `index + 1`);
  - no fundo/cabeçalho da coluna: acrescenta no fim (`rawIndex = cards.length`);
  - `moveCard` converte o índice bruto no índice da lista sem o card arrastado
    (se origem = destino e índice antigo < bruto, subtrai 1) e calcula a
    posição via `computePosition`.
- Botão “+ Adicionar card” abre a criação rápida; botão ✎ no cabeçalho da
  coluna abre o editor inline (nome, limite de WIP, “Salvar”, “Cancelar”,
  “Excluir coluna” com confirmação em dois cliques). `Esc` dentro do editor
  cancela e devolve o foco à coluna. Botão “+ Nova coluna” abre um formulário
  no rodapé do board (nome, WIP opcional).
- Tela inicial (`#/`): lista de boards (prefixo, nome, “Atualizado em …”) e
  formulário “Novo board” (nome, prefixo opcional com 2–6 caracteres
  alfanuméricos, checkbox de colunas padrão). Criar navega para `#/board/{id}`.
  O topo tem “← Boards”, botões “Paleta”, “Atalhos” e alternância de tema
  (escuro por padrão; preferência em `localStorage`).
- Toasts (`role="status"`) informam sucesso/erro; erros de movimento fazem
  rollback e mostram “Não foi possível mover o card. A posição anterior foi
  restaurada.”

### 6.5 Toque / mobile

- Em `(max-width: 720px), (pointer: coarse)`: todos os botões, ícones, campos,
  itens da paleta e tiles têm no mínimo **44px** de altura (`--tap`); campos
  usam fonte de 16px; `.card-move` tem 44×44px.
- Em `max-width: 720px`: `.board-columns` vira carrossel horizontal com
  `scroll-snap-type: x mandatory` e `scroll-snap-align: start` nas colunas
  (`min(86vw, 360px)`); rótulos de texto dos botões do topo somem (mantendo
  `aria-label`); modais ocupam a largura toda e ancoram na parte inferior;
  formulários empilham em uma coluna.
- Sem DnD por toque: a movimentação usa o seletor “Coluna” do `CardModal` e os
  botões `←`/`→` do card; criar/editar usam os mesmos botões com alvo de 44px.
- O header sticky não cobre o conteúdo; o body não rola com modal aberto.

### 6.6 Indicador de WIP

- Coluna com `wip_limit != null` mostra pill `contagem/limite` no cabeçalho
  (`data-testid="wip-badge"`, `role="status"`), ex.: `2/3`.
- Quando `contagem > wip_limit`: `data-wip-exceeded="true"` na coluna, pill
  âmbar com `⚠` e o texto “limite excedido”, borda âmbar na coluna e fundo
  âmbar no cabeçalho; `aria-label` anuncia “Limite de WIP excedido: X de Y”.
- Não bloqueia movimento nem criação de cards (é aviso).
- Sem `wip_limit`, nenhuma pill é exibida.

## 7. Casos de borda

| Caso | Comportamento |
|------|---------------|
| Board sem colunas | Mensagem “Este board ainda não tem colunas.” + botão “+ Nova coluna”; `focused = null`; atalhos de navegação são no-op |
| Coluna vazia | Foco horizontal pousa na coluna (`row = -1`); `j` entra no primeiro card quando existir; mostra texto “Sem cards. Pressione c ou use ‘Adicionar card’.” |
| Última coluna / primeira coluna | `Shift+l` na última / `Shift+h` na primeira → toast informativo, nada muda |
| Primeiro/último card | `Shift+k` no topo / `Shift+j` no fim → no-op; `j`/`k` além dos limites ficam no card extremo |
| Coluna destino mais curta | Índice da linha é limitado ao último card da coluna destino |
| Clicar em card com criação rápida aberta | Criação rápida fecha; foco vai para o card clicado; modal abre em seguida |
| Mover com `Shift+l` | Card vai para o **fim** da coluna seguinte e continua focado |
| `Shift+j/k` | Troca com o vizinho usando ponto médio; nas pontas usa `±1000`; a posição é persistida via `/move` |
| Precisão esgotada no frontend | `computePosition` retorna `null`; toast de erro; nada é alterado |
| Falha de API em movimento | Snapshots restaurados, foco volta à origem, toast de erro |
| Resposta atrasada de movimento | Reconciliada só se a posição otimista ainda for a atual (não sobrescreve jogada mais nova) |
| Excluir o último card de uma coluna | Foco vai para o cabeçalho da coluna |
| Excluir a coluna focada | Foco vai para o primeiro card da coluna vizinha (ou seu cabeçalho), ou `null` se o board ficar sem colunas |
| Excluir coluna com cards | `204`; cards removidos em cascata (algum `GET /api/cards/{id}` posterior → `404`) |
| Board inexistente em `#/board/{id}` | Tela de erro “Board não encontrado…” com “Tentar novamente” e “Voltar aos boards” |
| Backend indisponível | Tela de erro com dica do endereço do backend e botão “Tentar novamente” |
| Palavras repetidas em nomes | Permitido (não há unicidade de nome de board/coluna) |
| Prefixos iguais em boards diferentes | Permitido; `key_prefix` não é único, mas `cards.code` é único globalmente |
| Texto longo | Títulos quebram linha; descrição trunca em 2 linhas no card e aparece completa no modal; limites rígidos na API (200/10 000) |
| Acentos e maiúsculas na paleta | Busca é `toLowerCase()` simples; “documentação” e “Documentação” funcionam; acentos devem ser digitados |
| Digitar dentro de input/textarea/select | Atalhos globais ignorados; `Esc` fecha a camada (se houver) e restaura o foco |
| `Caps Lock` ligado | `h/j/k/l/c` continuam funcionando (normalização para minúsculas) |
| Segurar tecla | Navegação repete; ações mutáveis não repetem |
| `Enter` com foco no cabeçalho de coluna vazia | No-op |
| Payload inválido / prioridade `"critical"` | `400 bad_request` com envelope JSON (nunca 422) |
| `wip_limit: 0` ou `1000` | `400 bad_request` |
| `wip_limit: null` no PATCH | Remove o limite; campo omitido mantém |
| `position` não finita/ausente/string | `400 bad_request` |
| Mover para coluna de outro board | `400 bad_request`; card permanece onde estava |
| Mover para coluna inexistente / card inexistente | `404 not_found` |
| `PATCH` vazio (`{}`) em coluna/card | No-op com `200` (não altera `updated_at` do board) |
| Excluir card e criar outro | Código novo continua a sequência (não reutiliza) |
| Seed repetido | No-op (`Ok(false)`); nenhum card/coluna duplicado |

## 8. Critérios de aceite

**Backend e contrato**

- [x] `GET /health` → `200 {"status":"ok"}` (teste `health_openapi_and_scalar_are_served`).
- [x] `GET /openapi.json` é OpenAPI `3.1.0`, lista todas as rotas/métodos/schemas, enum de prioridade correto e respostas de erro documentadas; `GET /scalar` devolve HTML.
- [x] SQLite roda com WAL, `foreign_keys=1` e `busy_timeout=5000` (teste `sqlite_uses_wal_foreign_keys_and_busy_timeout`).
- [x] Criação de board com e sem colunas padrão; prefixo derivado/normalizado; validações 400/404 (testes `creates_board_with_default_columns_and_retrieves_it`, `board_validation_and_missing_board_errors`).
- [x] Colunas: criar no fim, renomear, reordenar por `position`, definir/remover `wip_limit`, excluir com cascata (teste `columns_can_be_created_renamed_reordered_limited_and_deleted`).
- [x] Cards: códigos sequenciais por board sem reutilização, posição no fim, prioridade padrão `medium`, PATCH parcial, validações (teste `cards_get_sequential_codes_and_can_be_updated`).
- [x] Movimento: entre colunas, reordenação na mesma coluna, no-op, validações e isolamento por board (teste `cards_move_between_columns_and_reorder_within_a_column`).
- [x] Seed idempotente com 1 board, 4 colunas, 8 cards e próximo código `KB-9` (teste `demo_seed_is_idempotent_and_creates_the_expected_board`).
- [x] JSON malformado / `Content-Type` ausente → 400 com envelope (teste `malformed_json_returns_the_standard_error_envelope`).
- [x] Posições fracionárias com append/prepend/midpoint, entradas inválidas, limites de `f64` e exaustão de precisão (18 testes unitários Rust).
- [x] Zero `unwrap()`/`expect()`/`panic!` em handlers; queries 100% parametrizadas; escritas com `BEGIN IMMEDIATE`.

**Frontend e UX**

- [x] Svelte 5 somente com Runes; `svelte-check` com 0 erros e 0 warnings; sem bibliotecas de UI.
- [x] Todos os atalhos da seção 6.1 implementados em `shortcuts.ts` + despacho em `App.svelte` (30 testes Vitest de resolução, alvo editável, camadas e clamp da grade).
- [x] Foco em grade com clamp, anel `data-focused="true"` distinto do hover, foco inicial no primeiro card e restauração de foco ao fechar camadas.
- [x] Criação rápida com `c` + `Enter`; modal do card com edição, prioridade, coluna, exclusão confirmada e armadilha de `Tab`; paleta com filtro por título/código, ações e `Esc`; ajuda com `?`.
- [x] Movimento/reordenação otimistas com rollback e proteção contra resposta atrasada.
- [x] Mouse: arrastar e soltar entre colunas e sobre cards (antes/depois), botões `←`/`→`, editor de coluna, nova coluna, criar board.
- [x] Toque: alvos de 44px, scroll horizontal com snap, seletor “Coluna” no modal movendo na hora, modal ancorado embaixo.
- [x] Indicador de WIP (`X/Y` e estado excedido) sem bloquear a movimentação.
- [x] Tema escuro padrão + tema claro persistido; UI em português.

**E2E (Playwright, 6 testes, banco novo com seed)**

- [x] 1. Board demo carrega com 4 colunas, 2 cards em cada, códigos `KB-1..KB-8` em ordem, WIP `2/3` e foco inicial em `KB-1`.
- [x] 2. `c` → digita título → `Enter` cria `KB-9` no fim do Backlog, focado, e persiste após `reload()`.
- [x] 3. `h/j/k/l` e setas navegam com clamp; `Shift+l` move o card criado para To Do e persiste após reload; `Shift+j`/`Shift+k` reordenam e persistem.
- [x] 4. `Ctrl+K` abre a paleta focada no input; filtro por título (“documentação” → só `KB-3`) e por código (`KB-4`); `Esc` fecha e restaura o foco; `Ctrl+K` alterna; `Enter` pula para o card focado e visível.
- [x] 5. Viewport `390×844` com `hasTouch`: board renderiza, colunas rolam na horizontal, botão primário do modal tem ≥44px, seletor “Coluna” move `KB-4` para Done, fechar restaura o foco e o estado persiste após reload.
- [x] 6. Arrastar `KB-2` do Backlog para To Do com o mouse move e persiste após reload.

**Qualidade e documentação**

- [x] `make lint`, `make test` e `make demo` verdes (ver relatório de entrega).
- [x] CI com jobs `backend`, `frontend`, `e2e` (relatório/traces como artefato em falha) e template de release por tag.
- [x] README (pt-BR), `AGENTS.md`, `CLAUDE.md`, arquitetura, design system, glossário, ADR 0001, template e esta spec.

## 9. Plano de testes

| Camada | Arquivo | Casos |
|--------|---------|-------|
| Unitário Rust | `backend/src/domain/positioning.rs`, `backend/src/models/board.rs` | 18 testes: append/prepend/midpoint, não finitos, limites fora de ordem, exaustão de precisão, bisseção repetida, `position_between`, derivação/validação de prefixo |
| Integração Rust | `backend/tests/api_integration.rs` | 9 testes: health/OpenAPI/Scalar, pragmas, boards, colunas, cards, movimento, seed, envelope de erro |
| Unitário frontend | `frontend/src/__tests__/shortcuts.test.ts` | 30 testes: navegação, ações de card, paleta/ajuda/camadas, `Esc`, bloqueio em input, `isEditableTarget`, helpers de grade |
| E2E Playwright | `e2e/tests/board.spec.ts` | 6 testes seriais descritos acima (desktop teclado, mouse DnD, mobile `390×844` com toque) |

Comandos: `make lint`, `make test`, `make test-e2e` (ou `make demo`). As portas
padrão são `3100` (API) e `5174` (Vite); se estiverem ocupadas:
`make demo PORT=3200 FRONTEND_PORT=5180`.

## 10. Questões abertas e próximos passos

- **Rebalanceamento de posições:** quando `PrecisionExhausted` ocorrer, expor
  um endpoint (ex.: `POST /api/boards/{id}/rebalance`) que redistribua colunas
  e cards em passos de 1000. Fora do escopo desta fatia.
- **Sprints e backlog:** `002-sprints-and-backlog.md` — entidade Sprint,
  associação de cards, backlog ordenado entre colunas (Drag & Drop e atalhos),
  filtros e busca rápida.
- **Binário único:** embutir `frontend/dist` com `rust-embed` e servir o SPA
  pelo Axum (o job `release` do CI já empacota binário + dist).
- **Colisão de posições no move:** hoje empates são desempatados por `id`; uma
  fatia futura pode validar/realocar posições no servidor.
- **Acessibilidade contínua:** revisar contraste do tema claro com ferramenta
  automática e adicionar testes de axe quando a suíte crescer.
