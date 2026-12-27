# ADR 0001 — Stack: Rust + Axum + SQLite + Svelte 5 + Scalar + Playwright

- **Status:** Aceita
- **Data:** 2026-12-27
- **Decisores:** Arquitetura do KeyBoard
- **Relacionados:** [`docs/architecture.md`](../architecture.md), [`docs/specs/001-boards-columns-cards-mvp.md`](../specs/001-boards-columns-cards-mvp.md)

## Contexto

O KeyBoard é um app de Kanban/Scrum **keyboard-first**, com paridade para mouse
e toque, que precisa ser:

- **leve** — backend com consumo de memória baixo, fácil de rodar em qualquer
  máquina, de preferência um único executável e um único arquivo de banco;
- **rápido de iterar** — frontend com feedback imediato, sem camadas de SSR ou
  bundlers pesados;
- **correto por contrato** — API documentada e testada (OpenAPI), já que o
  desenvolvimento segue SDD e o frontend é tipado;
- **testável de ponta a ponta** — incluindo teclado, arrastar e soltar com
  mouse e toque em viewport móvel.

O time é pequeno e o repositório é um monorepo. A escolha precisa favorecer
manutenção de longo prazo sem pagar custo operacional (sem Postgres, sem
containers obrigatórios, sem Node em produção).

## Decisão

1. **Backend em Rust (stable) com Axum + Tokio.**
   - Axum é enxuto, baseado em Tower, com extração tipada e bom suporte a
     estado compartilhado e middlewares (CORS, tracing).
   - Tokio é o runtime assíncrono maduro do ecossistema.
   - O baixo consumo de memória e o binário estático facilitam o caminho de
     “binário único” com `rust-embed`.

2. **SQLx 0.9 + SQLite com migrações embutidas (`sqlx::migrate!`).**
   - SQLite em modo **WAL**, `foreign_keys = ON`, `busy_timeout = 5000ms`,
     `synchronous = NORMAL` — leitores concorrentes com um escritor, sem
     servidor de banco.
   - SQLx dá queries assíncronas, pool, transações (`BEGIN IMMEDIATE` para
     escrita) e migrações versionadas com checksum, sem ORM.
   - Posições fracionárias (`REAL`) evitam reescrever linhas vizinhas ao
     reordenar.

3. **Utoipa 6 + utoipa-axum + utoipa-scalar para o contrato.**
   - As anotações `#[utoipa::path]` ficam coladas nos handlers; o
     `OpenApiRouter` monta rotas e documento OpenAPI 3.1 a partir da mesma
     fonte, eliminando drift.
   - O Scalar serve uma UI interativa moderna em `/scalar` sem depender de
     Swagger UI.

4. **Frontend em Svelte 5 (somente Runes) + Vite + TypeScript estrito, SPA puro.**
   - Runes (`$state`, `$derived`, `$effect`, `$props`) dão reatividade granular
     com pouco código; o compilador gera JS enxuto (~93 KB no build 001).
   - Vite dá dev server instantâneo com proxy para a API e build estático
     simples de embutir no backend depois.
   - Sem SvelteKit/SSR: o app é uma SPA local, não precisa de SEO nem de
     renderização no servidor. Roteamento por hash (`#/board/{id}`) elimina
     configuração de fallback.
   - CSS puro com custom properties em vez de biblioteca de componentes:
     controle total do foco, do contraste e dos alvos de toque de 44px.

5. **Playwright (Chromium) para E2E.**
   - Cobre teclado real (`page.keyboard`), arrastar e soltar com mouse
     (`dragTo`) e toque (`hasTouch`, `tap()`) no mesmo runner.
   - Roda contra backend + Vite reais com um banco SQLite novo e semeado.

6. **Makefile como entrada única** (`make setup`, `dev`, `test`, `test-e2e`,
   `demo`, `lint`, `build`), com portas padrão 3100/5174 (fora das usuais
   3000/5173) sobrescrevíveis por `PORT`/`FRONTEND_PORT`.

## Alternativas consideradas

| Alternativa | Por que não |
|-------------|-------------|
| **Backend em Go (Gin/Echo/Fiber)** | Excelente footprint e deploy simples, mas o ecossistema de OpenAPI code-first e de SQLite migrado é menos integrado que Utoipa+SQLx; Rust foi preferido pela segurança de tipos e pelo alinhamento com o resto do stack. |
| **Backend em Node (Fastify/NestJS)** | Mesma linguagem do frontend, porém consome mais memória em repouso, exige runtime Node em produção e o binário único fica mais pesado. |
| **PostgreSQL** | Mais recursos (busca textual, `NUMERIC`, concorrência real), mas exige servidor/container e operação; para um board local/pequeno o SQLite em WAL é suficiente e mais simples. Migrar depois é possível via SQLx. |
| **SQLite sem WAL** | O modo padrão (rollback journal) bloqueia leitores durante escritas e gera mais `SQLITE_BUSY`; WAL é o ajuste padrão para concorrência leve. |
| **Prisma/Diesel/SeaORM** | ORM adiciona mágica e peso; SQL parametrizado com SQLx é direto, previsível e mantém o SQL visível nas rotas. |
| **React ou Vue** | Ambos são viáveis; Svelte 5 com Runes entrega menos boilerplate, bundle menor e reatividade sem hooks/VDOM, alinhado ao objetivo de leveza. |
| **SvelteKit (SSR)** | Traz complexidade de rotas/arquivos e servidor Node; desnecessário para uma SPA de uso local/equipe. |
| **Biblioteca de UI (MUI, shadcn, Flowbite)** | Dificulta um foco de teclado sob medida e incha o bundle; o design system próprio tem poucos tokens e componentes. |
| **Swagger UI / Redoc** | Funcionam, mas o Scalar tem UI mais moderna, melhor leitura em telas pequenas e integração direta com `utoipa-scalar`. |
| **Cypress** | Bom para E2E, porém o Playwright tem suporte de primeira classe a múltiplos contextos (toque), `hasTouch`/`isMobile`, trace viewer e execução paralela sem serviço proprietário. |
| **HTML5 DnD apenas** | Não funciona em toque; mantivemos HTML5 DnD para mouse e criamos caminhos explícitos (botões `←`/`→` e seletor de coluna no modal) para toque. |

## Consequências

**Positivas**

- Um único processo backend e um arquivo SQLite: rodar localmente é trivial e
  o consumo de memória é baixo.
- Contrato OpenAPI sempre em sincronia com o código, verificado por teste de
  integração.
- Frontend leve, tipado e com foco de teclado controlável de ponta a ponta.
- Testes em três níveis (unitário, integração com SQLite real, E2E com
  navegador real) rodando em minutos.
- Caminho claro para binário único (`rust-embed`) e para release por tag no CI.

**Negativas / trade-offs**

- Rust exige mais tempo de compilação e uma curva de aprendizado maior que
  Node/Go para contribuidores novos.
- SQLite tem um escritor por vez; escritas concorrentes em escala grande
  exigiriam migração para Postgres (SQLx facilita).
- Posições fracionárias podem esgotar a precisão de `f64` após muitas
  inserções no mesmo intervalo; é preciso rebalancear (documentado como
  limitação).
- Utoipa/utoipa-axum/utoipa-scalar evoluem rápido; versões estão fixadas no
  `Cargo.lock` e atualizações exigem rodar lint, testes e E2E.
- A UI em Svelte 5 Runes ainda tem menos componentes de terceiros prontos;
  assumimos o custo de manter nosso próprio CSS/design system.
- Sem SSR: SEO não é objetivo; se um dia for, será preciso outra camada.

## Acompanhamento

- Implementar rebalanceamento de posições quando `PrecisionExhausted`
  ocorrer com frequência.
- Embutir `frontend/dist` com `rust-embed` para distribuir um binário único.
- A spec 002 entregou a colinha de atalhos, o tutorial guiado e o ciclo de vida
  `make up/down/status/demo-up/demo-reset` (`scripts/dev-stack.sh`).
- Próxima spec: `003-sprints-and-backlog.md`.
