# Arquitetura do KeyBoard

Este documento descreve como o KeyBoard é organizado, como as decisões se
conectam e quais caminhos estão abertos para as próximas fatias verticais.
Para o contrato de desenvolvimento (regras e fluxo SDD), veja
[`AGENTS.md`](../AGENTS.md). Para a decisão de stack, veja o
[ADR 0001](adr/0001-stack-rust-sqlite-svelte5.md).

## 1. Princípios

1. **Teclado em primeiro lugar, sem excluir ninguém.** Toda ação tem caminho
   por teclado, mouse e toque; a grade de foco é um cidadão de primeira classe
   do frontend, não um extra.
2. **Um contrato só.** O backend é a única fonte de verdade para schema e
   regras; o OpenAPI 3.1 é gerado das mesmas anotações que registram as rotas.
3. **Pegada mínima.** Um binário Rust e um arquivo SQLite. Sem ORM pesado, sem
   Node em produção, sem banco externo.
4. **SDD.** Spec antes de código; migrações append-only; mudanças de rota
   atualizam Utoipa, testes e documentação no mesmo passo.
5. **Simplicidade explícita.** Posições fracionárias em vez de reescrever
   linhas vizinhas; estado do board em um único lugar no frontend; nenhuma
   biblioteca de UI pesada.

## 2. Visão geral do monorepo

```text
┌──────────────────────────────┐        HTTP/JSON         ┌──────────────────────────────┐
│  frontend/ (Svelte 5 + Vite) │  ──────────────────────▶ │  backend/ (Rust + Axum)      │
│  SPA, runes, app.css         │  ◀────────────────────── │  /api/*, /health, /openapi,  │
│  src/lib/api/client.ts       │        JSON/envelope     │  /scalar                     │
│  src/lib/keyboard/shortcuts  │                          └──────────────┬───────────────┘
└──────────────────────────────┘                                         │ SQLx (pool)
                                                                         ▼
┌──────────────────────────────┐        Playwright        ┌──────────────────────────────┐
│  e2e/ (Playwright Chromium)  │  ──────────────────────▶ │  SQLite (WAL) data/*.db      │
└──────────────────────────────┘                          └──────────────────────────────┘
```

| Pasta | Responsabilidade | Não faz |
|-------|------------------|---------|
| `backend/` | API HTTP, validação, persistência, OpenAPI/Scalar, seed | Não serve o SPA em produção (ainda) |
| `frontend/` | SPA, estado do board, foco/atalhos, apresentação | Não acessa SQLite nem conhece SQL |
| `e2e/` | Fluxos reais no navegador (teclado, mouse, toque) | Não substitui testes de integração |
| `docs/` | Specs, ADR, arquitetura, design system, glossário | Não é gerado automaticamente |
| `.github/workflows/` | CI e template de release | Não faz deploy |

### Backend (`backend/src`)

```text
main.rs            bootstrap: tracing → config → db::init → seed → serve + shutdown
lib.rs             reexporta router/estado para o binário e para os testes
config.rs          Config::from_env (HOST, PORT, DATABASE_URL, SEED_DEMO, CORS_ORIGINS)
db.rs              pool SQLite (WAL, foreign_keys, busy_timeout, synchronous), migrate!
error.rs           AppError → { "error": { code, message } }, ApiJson<T>, From<sqlx::Error>
seed.rs            seed idempotente do board "KeyBoard MVP" (KB-1..KB-8)
domain/positioning.rs   funções puras de posição fracionária + testes unitários
models/            Board, Column, Card, payloads e validação (ToSchema + FromRow)
routes/            health, boards, columns, cards; ApiDoc (utoipa) e build_router
```

Fluxo de uma requisição:

```text
Axum Router (CORS → TraceLayer → rota)
  → ApiJson<T>          erros de JSON/tipo/enum viram 400 bad_request
  → handler             valida com helpers de models/, abre transação IMMEDIATE se escrever
  → SQLx (queries parametrizadas com ?)  → SQLite
  → Result<Json<T>, AppError>             Ok: 200/201/204 | Err: envelope JSON + status
```

Camadas e dependências: `routes` depende de `models`, `domain`, `error` e `db`;
`models` depende de `error`; `domain` não depende de nada de I/O. O `AppState`
é só `{ pool: SqlitePool }` (clonável e barato).

## 3. SQLite: WAL, concorrência e integridade

Toda conexão é aberta por `db::connect` com:

| PRAGMA / opção | Valor | Por quê |
|----------------|-------|---------|
| `journal_mode` | `WAL` | leitores não bloqueiam o escritor e vice-versa; leituras ficam consistentes durante escritas |
| `foreign_keys` | `ON` | `ON DELETE CASCADE` de colunas/cards realmente acontece (o SQLite não liga por padrão) |
| `busy_timeout` | `5000 ms` | em vez de falhar na hora com `SQLITE_BUSY`, espera até 5 s por um lock curto |
| `synchronous` | `NORMAL` | seguro em WAL e muito mais rápido que `FULL` |
| `create_if_missing` | `true` | o diretório pai é criado por `ensure_parent_dir` antes de conectar |

**Concorrência.** O SQLite (em arquivo) aceita **um escritor por vez** e vários
leitores simultâneos. O pool tem no máximo 8 conexões e timeout de aquisição de
5 s. Toda transação de escrita usa `pool.begin_with("BEGIN IMMEDIATE")`: o lock
de escrita é adquirido já no `BEGIN`, respeitando o `busy_timeout`, em vez de
tentar promover uma transação deferida depois de outra escrita ter commitado
(o que falharia com `SQLITE_BUSY_SNAPSHOT` sem esperar). Isso serializa:

- geração de código sequencial de card (`KB-n`) + `MAX(position)` + insert;
- criação de board com colunas padrão, de coluna no fim do board;
- move/update/delete que também tocam `boards.updated_at`;
- seed de demonstração (checagem + inserts).

Para o volume de um app local (ou de um time pequeno), isso é mais que
suficiente. Ainda assim, `create_card` mantém um laço de até 5 tentativas caso
uma violação de unicidade de `code` aconteça (por exemplo, dois processos
distintos usando o mesmo arquivo), devolvendo `409 conflict` se todas falharem.

**Integridade no schema** (`backend/migrations/0001_init.sql`):

- `columns.board_id → boards.id ON DELETE CASCADE`;
- `cards.board_id → boards.id ON DELETE CASCADE`;
- `cards.column_id → columns.id ON DELETE CASCADE` (excluir coluna remove seus cards);
- `cards.code UNIQUE` (único globalmente, não só por board);
- `CHECK (priority IN ('low','medium','high','urgent'))`;
- índices `columns(board_id, position)`, `cards(column_id, position)` e `cards(board_id)`.

**Migrações** são embutidas no binário em tempo de compilação
(`sqlx::migrate!("./migrations")`) e aplicadas no boot. O SQLx guarda o
checksum de cada migração aplicada: nunca edite uma migração já aplicada — crie
`0002_...sql`.

**Tempo e IDs.** Timestamps são strings RFC 3339 em UTC com milissegundos
(`2026-01-15T12:00:00.000Z`), geradas por `routes::now_utc()`; IDs são UUID v4
em texto. Ordenações usam `position ASC, id ASC` como desempate determinístico.

## 4. Posições fracionárias

Cada coluna e cada card tem `position REAL`. A ordenação é sempre por
`position` crescente; reordenar é atualizar **uma linha**.

| Situação | Fórmula | Exemplo |
|----------|---------|---------|
| lista vazia | `STEP = 1000` | `1000` |
| acrescentar no fim | `última + 1000` | `2000`, `3000`, … |
| inserir no início | `primeira − 1000` | `0`, `-1000`, … (negativos são válidos) |
| inserir entre dois vizinhos | ponto médio `a + (b − a) / 2` | entre `1000` e `2000` → `1500` |

O backend implementa isso em `domain/positioning.rs`
(`append_position`, `prepend_position`, `midpoint`, `position_between`) com
tratamento de borda:

- entradas não finitas (`NaN`, infinito) → `NonFinite`;
- limites fora de ordem (`before >= after`) → `InvalidBounds`;
- resultado que não é estritamente maior/menor ou que não cabe entre os
  vizinhos (precisão de `f64` esgotada após ~52 inserções no mesmo vão, ou
  `f64::MAX`) → `PrecisionExhausted`.

O **frontend espelha as mesmas fórmulas** em `computePosition`
(`frontend/src/App.svelte`) ao mover/reordenar de forma otimista: ele calcula a
posição e a envia em `POST /api/cards/{id}/move`. Se `computePosition` detectar
que o ponto médio não é representável, a ação é abortada com aviso, sem
corromper a ordem. O backend valida que `position` é finita (`400` caso
contrário) e grava o valor recebido.

**Limitação conhecida:** não há rebalanceamento automático. Se a precisão se
esgotar, a operação é recusada com uma mensagem pedindo reorganização; um
endpoint de rebalanceamento (`POST /api/boards/{id}/rebalance`) é candidato
natural para uma próxima fatia.

## 5. Contrato da API: Utoipa → OpenAPI 3.1 → Scalar

```text
#[utoipa::path(...)] nos handlers      #[derive(ToSchema)] nos modelos
            │                                      │
            └──────────────┬───────────────────────┘
                           ▼
        OpenApiRouter (utoipa-axum) + routes!(handler...)
                           │  coleta paths, operações, parâmetros,
                           │  request bodies, respostas e schemas
                           ▼
        OpenApiRouter::with_openapi(ApiDoc::openapi()).split_for_parts()
                           │
              ┌────────────┴─────────────┐
              ▼                          ▼
   GET /openapi.json (JSON)      GET /scalar (HTML do utoipa-scalar)
```

- `routes/mod.rs` define `ApiDoc` (título, versão, descrição, tags e schemas)
  e `build_router(state, cors_origins)`.
- Cada módulo de rota expõe `pub fn router() -> OpenApiRouter<AppState>` e os
  handlers anotados com `#[utoipa::path(...)]` (tag, `operation_id`, `params`,
  `request_body`, respostas de sucesso e de erro com `body = ErrorResponse`).
- `GET /openapi.json` devolve o documento gerado; `GET /scalar` serve a UI
  interativa do Scalar apontando para esse documento.
- O teste de integração `health_openapi_and_scalar_are_served` falha se um path,
  método ou schema esperado sumir, se a versão deixar de ser `3.1.0`, se o enum
  de `Priority` mudar ou se `/scalar` deixar de responder HTML. Ou seja: **o
  contrato é testado**, não só publicado.
- No frontend, `src/lib/api/types.ts` espelha os schemas e `client.ts` é o
  único módulo que chama `fetch`, traduzindo erros para `ApiError`
  (`status`, `code`, `message`).

## 6. Frontend: estado, runes e camadas

- **Svelte 5 puro com Runes** (`$state`, `$derived`, `$derived.by`, `$effect`,
  `$props`). Sem SvelteKit, sem SSR, sem stores legados, sem `$:`.
- **Roteamento por hash** (`#/`, `#/board/{id}`): não exige fallback de
  servidor no dev nem em um futuro binário único; `hashchange` dispara
  `activateRoute`.
- **Estado do board em `App.svelte`**: `currentBoard` é a única fonte de
  verdade (colunas e cards sempre ordenados por `position`); os componentes
  recebem dados e callbacks via props. `BoardView`, `Column`, `CardItem`,
  `CardModal`, `CommandPalette` e `ShortcutHelpModal` são apresentacionais.
- **Camadas (layers):** `paletteOpen`, `helpOpen`, `editingCardId` e
  `quickCreateColumnId` formam `layerOpen`. Enquanto `layerOpen` é verdadeiro,
  os atalhos globais ficam bloqueados (exceto `Esc`, e `Ctrl+K` para
  abrir/fechar a paleta). Um modal por vez; abrir um fecha os demais.
- **Sem `fetch` fora de `client.ts`** e sem `localStorage` além do tema
  (`kb-theme`, escuro por padrão).

## 7. Motor de foco e teclado

### Modelo de grade

O foco é `{ columnId, cardId | null }`. `cardId === null` representa a própria
coluna (cabeçalho), usado quando a coluna está vazia. A linha `row` é:

- `-1` → cabeçalho da coluna;
- `0..n-1` → índice do card na coluna.

Regras (funções puras em `src/lib/keyboard/shortcuts.ts`):

| Movimento | Regra |
|-----------|-------|
| `h`/`←`, `l`/`→` | vai para a coluna vizinha; linha destino = `min(max(row, 0), cardsDestino − 1)`, ou `-1` se a coluna destino estiver vazia (`targetRowForColumn`) |
| `j`/`↓`, `k`/`↑` | dentro da coluna: do cabeçalho (`-1`), `j` entra no primeiro card e `k` fica; nos cards, `clamp(row + delta, 0, n − 1)` (`rowAfterVerticalMove`) |
| `Shift+h`/`Shift+l` | move o card focado para a coluna anterior/seguinte, **no fim** dela; foco acompanha o card |
| `Shift+j`/`Shift+k` | troca o card focado com o vizinho de baixo/cima na mesma coluna |
| `c` | abre o campo inline na coluna focada; `Enter` cria, `Esc` cancela |
| `Enter` | abre o `CardModal` do card focado |
| `Ctrl+K` / `Cmd+K` | alterna a paleta (fecha se já estiver aberta, inclusive com o foco no input dela) |
| `?` | abre a ajuda de atalhos |
| `Esc` | fecha a camada do topo (`palette → help → card modal → quick create`) |

### Resolução de teclas

`resolveShortcut(input, { editable, layerOpen })` é pura e testada:

1. `Esc` → `close-layer` se `layerOpen`; senão `null`.
2. `editable || layerOpen` → `null` (qualquer outra tecla).
3. `Ctrl`/`Cmd`+`K` (sem Alt/Shift) → `toggle-palette`; outras combinações com
   modificador → `null` (atalhos do navegador continuam funcionando).
4. `Shift` + `h/l/j/k` → ações de mover/reordenar; `Shift+?` → ajuda.
5. Letras minúsculas (funciona com Caps Lock) e setas → navegação/ações.

`isEditableTarget` cobre `INPUT`, `TEXTAREA`, `SELECT`, `isContentEditable` e
`[contenteditable]` (exceto `"false"`). No `keydown` global, `Ctrl+K` é
tratado antes do resolvedor para poder fechar a paleta a partir do próprio
input; `event.defaultPrevented`, `event.isComposing` e repetição de teclas
mutáveis são ignorados.

### Foco no DOM e restauração

- Um `$effect` observa `focused`, `layerOpen` e a existência do board: quando
  não há camada aberta, ele foca o botão `.card-main` do card ativo (ou a
  `section` da coluna, com `tabindex="-1"`) e chama
  `scrollIntoView({ block: 'nearest', inline: 'nearest' })`.
- Ao abrir uma camada, o efeito não interfere: o modal/paleta foca seu próprio
  primeiro campo e prende `Tab` com `trapTabKey`. Ao fechar, `layerOpen` volta a
  `false`, o efeito roda de novo e o foco retorna ao card ativo — a restauração
  é consequência do estado, não de callbacks espalhados.
- O card focado recebe `data-focused="true"` (anel azul + barra lateral) e
  `tabindex="0"`; os demais ficam com `tabindex="-1"` (roving tabindex). Focar
  um card com o mouse atualiza `focused`, então o teclado continua de onde o
  mouse parou.
- `$effect` também mantém `data-theme` no `<html>`, `modal-open` no `<body>`
  (trava o scroll de fundo) e persiste o tema.

### Atualizações otimistas e rollback

`moveCard(cardId, targetColumnId, rawIndex)`:

1. Calcula o índice de inserção na lista destino **sem** o card (ajustando
   quando origem e destino são a mesma coluna, para o caso de arrastar para
   baixo) e a nova posição via `computePosition`.
2. Tira um snapshot raso dos cards das colunas envolvidas.
3. Aplica a mudança no estado (remove da origem, insere no destino, reordena,
   move `focused`).
4. Chama `POST /api/cards/{id}/move`. Se falhar, restaura os snapshots, devolve
   o foco e mostra um toast de erro. Se tiver sucesso, reconcilia
   `position/updated_at` do servidor apenas se nenhuma jogada otimista mais
   nova já tiver mudado a posição daquele card.

Reordenar com `Shift+j/k` usa o mesmo caminho, passando a coluna atual como
destino. Criar card, salvar, excluir e mexer em colunas só alteram o estado
depois da resposta da API (com toast de erro em falha).

## 8. Paridade mouse / teclado / toque

| Ação | Teclado | Mouse | Toque |
|------|---------|-------|-------|
| Focar | `h/j/k/l`, setas, `Tab` | clique foca o card e abre o modal | toque abre o modal |
| Mover entre colunas | `Shift+h/l` | arrastar e soltar na coluna; ou botões `←`/`→` | seletor “Coluna” no modal; botões `←`/`→` |
| Reordenar na coluna | `Shift+j/k` | arrastar e soltar sobre um card (metade de cima = antes, metade de baixo = depois); soltar no fundo da coluna = fim | seletor “Coluna” no modal |
| Criar card | `c` + `Enter` | botão **+ Adicionar card** (abre o mesmo campo inline) | mesmo botão, alvo ≥ 44px |
| Editar card | `Enter` | clique no card | toque no card |
| Editar coluna | `Tab` até o botão ✎ | botão ✎ | botão ✎ (44px) |
| Nova coluna | `Tab` até **+ Nova coluna** | botão **+ Nova coluna** | botão **+ Nova coluna** |
| Paleta / ajuda | `Ctrl+K`/`Cmd+K`, `?` | botões no topo | botões no topo (ícones com `aria-label`) |

**Drag & drop (mouse):** HTML5 DnD nativo (`draggable="true"` no card;
`dragstart` guarda o id em `dataTransfer` e no estado `draggingCardId`;
`dragover`/`drop` na coluna e em cada card). A coluna destaca com `.drag-over`.
Soltar sobre um card calcula o índice bruto pela metade superior/inferior do
alvo; soltar no fundo da coluna usa `cards.length` (fim). O `drop` é convertido
na mesma chamada `moveCard` do teclado — uma única implementação de movimento.

**Toque:** HTML5 DnD não funciona em telas de toque, então a paridade vem de
controles explícitos: botões `←`/`→` em cada card e o seletor “Coluna” dentro do
`CardModal` (a troca dispara `POST /move` na hora, sem precisar salvar). Em
`(max-width: 720px), (pointer: coarse)`: alvos interativos com `min-height:
44px` (`--tap`), campos com fonte de 16px, colunas com `scroll-snap-type: x
mandatory`, modal ancorado na parte inferior. O Playwright testa isso em um
contexto `390×844` com `hasTouch: true` e `tap()`.

## 8.1. Colinha de atalhos e tutorial guiado (spec 002)

- **Colinha (`ShortcutCheatsheet.svelte`):** vive no `.board-footer`, à direita
  de “+ Nova coluna”, em fluxo normal (quando expande, encurta a área de
  colunas em vez de cobrir cards). Lista os 11 comandos, recolhe/expande com
  preferência em `localStorage` (`kb-cheatsheet-collapsed`; padrão expandida no
  desktop e recolhida em `≤ 720px`) e oferece o botão “Tutorial”. Não é
  camada: não entra em `layerOpen` e não interfere nos atalhos.
- **Tutorial (`TutorialOverlay.svelte`):** camada (`tutorialOpen` em
  `layerOpen`/`closeTopLayer`) com 6 passos; cada passo tem um seletor de alvo
  real (`[data-testid="card"][data-focused="true"]`, `add-card-button`,
  `open-palette`, `cheatsheet`), mede `getBoundingClientRect()` após
  `scrollIntoView` e desenha um “spotlight” (retângulo com borda `--focus` e
  `box-shadow` gigante com `--backdrop`) sobre o alvo. O cartão do diálogo é
  fixo, centralizado na horizontal, e vai para o topo se o alvo estiver na
  metade inferior da janela (ou para a base caso contrário), nunca cobrindo o
  alvo. Recalcula em `resize` e a cada troca de passo.
- **Fluxo de abertura:** `loadBoard` chama `startTutorial()` quando
  `localStorage['kb-tutorial-v1'] !== 'done'` e há board carregado; fechar
  (concluir, pular, `Esc` ou trocar de rota) grava `'done'`. Reabertura manual:
  botão “Tutorial” da colinha, “Tutorial guiado” na ajuda ou ação “Abrir
  tutorial guiado” na paleta. Sem `localStorage`, o tutorial não abre sozinho.
- **Teclado:** foco inicial e a cada passo no botão primário (Próximo/Concluir);
  `ArrowRight`/`ArrowLeft` avançam/voltam; `Tab` preso ao cartão; `Esc` cai no
  fluxo global de camadas (`close-layer` → `closeTutorial`), e o efeito de foco
  devolve o foco ao card ativo.
- **Toast** foi movido para o topo central (abaixo da topbar) para não disputar
  espaço com o rodapé/colinha.

## 9. Testes e verificação

```text
          Playwright E2E (7 testes, Chromium, banco novo + seed)
        ─────────────────────────────────────────────────────────
        Integração Rust (9 testes, router real + SQLite temporário real)
      ─────────────────────────────────────────────────────────────
      Unitários Rust (posições, prefixo) + Vitest (atalhos, foco)
```

- **Ciclo de vida dos servidores** (`scripts/dev-stack.sh`, chamado pelos
  alvos `dev`, `up`, `down`, `status`, `test-e2e`, `demo-reset`, `demo-up`):
  - `make dev` roda em primeiro plano (Ctrl+C encerra os dois via `trap`);
    `make up` sobe em segundo plano com logs em `data/run/*.log` e retorna o
    terminal; `make down` encerra os dois.
  - Os PIDs ficam em `data/run/{backend,frontend}.pid`. Antes de qualquer
    sinal, o script confere a linha de comando **e** o diretório de trabalho
    (`/proc/<pid>/cwd`) para provar que o processo pertence a este repositório;
    para instâncias antigas sem pid file, usa o processo escutando na nossa
    porta com a mesma verificação. Processos de outros projetos nunca são
    tocados.
  - Se uma porta necessária já estiver em uso, o comando falha com mensagem
    clara e **não altera nada** (`make down` se for o KeyBoard, ou
    `PORT`/`FRONTEND_PORT` alternativos).
  - `make demo-up` = `down` + apaga `data/*.db*` + `up` com `SEED_DEMO=true` e
    banco novo; `make demo-reset` = `down` + apaga bancos/logs (ambiente limpo
    para depurar).
- `make test` roda unitários e integração; `make test-e2e` (e `make demo`)
  recusa rodar se as portas estiverem ocupadas, recria `data/demo.db`, sobe
  backend e Vite em background, espera os dois responderem com marcadores que
  provam a identidade de cada serviço (`"status":"ok"` e `id="app"`), roda o
  Playwright e derruba tudo via `trap`.
- O E2E é serial porque compartilha o banco; os testes foram escritos em
  sequência (criar → mover → navegar → paleta → mobile → arrastar → colinha e
  tutorial). Cada teste roda em um contexto de navegador novo, então o
  tutorial guiado abre sozinho na primeira visita ao board; o helper
  `openDemoBoard` o dispensa pelo botão “Pular tutorial”, e o teste 7 exercita
  o fluxo completo.
- `make lint` = `cargo fmt --check` + `cargo clippy --all-targets -- -D
  warnings` + `svelte-check` (deve terminar com 0 erros e 0 warnings).
- O CI (`.github/workflows/ci.yml`) roda os três jobs em paralelo quando
  possível (`e2e` depende de `backend` e `frontend`) e tem um job de release
  habilitado apenas para tags `v*`.

## 10. Caminho para produção: binário único com `rust-embed`

Hoje o SPA é servido pelo Vite em desenvolvimento e `make build` gera dois
artefatos (`frontend/dist` e `backend/target/release/kb-backend`). O próximo
passo natural, já preparado no template de release do CI, é embutir o
frontend no binário:

1. `cargo build --release` do backend com o `frontend/dist` presente.
2. Adicionar `rust-embed` (com a feature que comprime/omite em debug) apontando
   para `../frontend/dist` (ou um caminho copiado no build) e expor um fallback
   no Axum:
   - rotas `/api/*`, `/health`, `/openapi.json`, `/scalar` continuam no
     backend;
   - qualquer `GET` fora dessas rotas devolve o arquivo estático correspondente
     (com `Content-Type` e cache adequados) ou `index.html` (o roteamento por
     hash nem precisa de fallback para rotas profundas, mas o fallback cobre
     `/`);
   - assets com hash (`assets/*`) podem ter `Cache-Control: immutable`.
3. Com o SPA na mesma origem, `CORS_ORIGINS` deixa de ser necessário em
   produção (basta não configurar origens ou apontar para o próprio domínio) e
   o deploy vira “copie um executável e aponte `DATABASE_URL` para um arquivo
   persistente”.
4. O job `release` do CI já monta um pacote com o binário release, o
   `frontend/dist` e a licença; quando o `rust-embed` entrar, o pacote passa a
   conter só o executável (e o `README`/`LICENSE`), e o passo final pode
   anexá-lo a uma GitHub Release.

Até lá, para servir o SPA separado do backend, defina `VITE_API_BASE_URL` no
build do frontend (ex.: `http://127.0.0.1:3100`) e mantenha a origem do
frontend em `CORS_ORIGINS`.

## 11. Decisões e próximos passos

- Decisão de stack: [ADR 0001](adr/0001-stack-rust-sqlite-svelte5.md).
- Especificações implementadas: [spec 001](specs/001-boards-columns-cards-mvp.md)
  (boards, colunas, cards, atalhos, paridade mouse/toque) e
  [spec 002](specs/002-keyboard-cheatsheet-and-tutorial.md) (colinha de atalhos
  no rodapé, tutorial guiado de 6 passos, ciclo de vida `up`/`down`/`status`/
  `demo-up`/`demo-reset`).
- Próxima fatia recomendada: `003-sprints-and-backlog.md` (Sprints, backlog
  ordenado entre colunas, filtros), seguida de rebalanceamento de posições,
  `rust-embed` e exportação CSV.
