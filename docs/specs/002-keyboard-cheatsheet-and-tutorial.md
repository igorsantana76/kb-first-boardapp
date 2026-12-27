# Spec 002 — Colinha de atalhos e tutorial guiado

| Campo | Valor |
|-------|-------|
| **Spec** | `002-keyboard-cheatsheet-and-tutorial` |
| **Status** | Implementada |
| **Data** | 2026-12-27 |
| **Autor(es)** | Arquitetura do KeyBoard |
| **Relacionados** | [Spec 001](001-boards-columns-cards-mvp.md), [Design system](../design-system.md), [Arquitetura](../architecture.md), [Glossário](../ubiquitous-language.md) |

## 1. Contexto

A fatia 001 entregou todos os atalhos de teclado, mas eles só ficam visíveis
na ajuda completa (`?`) — quem está começando precisa decorar de memória ou
abrir um modal que tapa o board. Dois problemas reais:

1. **Memorização:** não existe uma referência rápida e sempre à vista no canto
   da tela enquanto o usuário trabalha.
2. **Onboarding:** um usuário novo não descobre sozinho o que é o anel de foco,
   que `Shift+l` move o card, que `c` cria na coluna focada ou que `Ctrl+K`
   abre a paleta.

Esta fatia adiciona uma **colinha de atalhos** no canto inferior do board e um
**tutorial guiado** (tour com destaque visual sobre os elementos reais da
interface), sem tocar no backend, no schema ou no contrato da API.

## 2. Objetivos

- [x] Colinha de atalhos sempre disponível no canto inferior direito do board,
      listando **todos** os atalhos de teclado (11 comandos).
- [x] Colinha recolhível/expansível com preferência persistida; expandida por
      padrão no desktop e recolhida por padrão em telas pequenas (≤ 720px).
- [x] Tutorial guiado com 6 passos, cada um destacando um elemento real da
      interface (card focado, botão de adicionar card, botão da paleta,
      colinha) com texto em português e as teclas correspondentes.
- [x] Tutorial abre automaticamente na **primeira visita a um board** e nunca
      mais automaticamente depois de fechado/concluído; pode ser reaberto pela
      colinha, pela ajuda (`?`) e pela paleta (`Ctrl+K`).
- [x] Teclado no tutorial: `→`/`Enter` avançam, `←` volta, `Esc` fecha e
      restaura o foco no card ativo; `Tab` fica preso ao cartão do tutorial.
- [x] Layout em fluxo (a colinha ocupa espaço no rodapé do board, não cobre
      cards); toast movido para o topo para não conflitar com o rodapé.
- [x] Testes E2E cobrindo tutorial e colinha; testes existentes continuam
      verdes (o helper E2E pula o tutorial automático).

## 3. Não-objetivos

- Mudanças no backend, schema, rotas ou OpenAPI (nenhuma).
- Reprodução de mídia, vídeos ou animações complexas no tutorial.
- Persistência do tutorial “por usuário” no servidor (é apenas `localStorage`).
- Tour guiado em outras telas (home) ou em modais.
- Nova biblioteca de UI ou de tour (tudo em Svelte 5 + CSS puro).
- Sprints/backlog (continua previsto para `003-sprints-and-backlog.md`).

## 4. Modelo de dados

Nenhuma mudança de schema ou de API. Apenas duas chaves de `localStorage`:

| Chave | Valores | Significado |
|-------|---------|-------------|
| `kb-cheatsheet-collapsed` | `'1'` / `'0'` | Colinha recolhida (`1`) ou expandida (`0`). Ausente: expandida no desktop, recolhida se `matchMedia('(max-width: 720px)')` casar |
| `kb-tutorial-v1` | `'done'` | Tutorial já foi concluído, pulado ou fechado; não abre mais sozinho. Ausente: abre sozinho na primeira visita a um board |

Se o `localStorage` estiver indisponível (modo privado restritivo), a colinha
usa o padrão por viewport e o tutorial é tratado como já visto (não trava a
experiência nem reaparece a cada reload).

Novos termos no glossário: **Cheat sheet / Colinha de atalhos** e **Guided
tutorial / Tutorial guiado**.

## 5. Contrato da API

Inalterado. Nenhuma rota, schema ou anotação Utoipa é modificada nesta fatia.

## 6. UX de teclado, mouse e toque

### 6.1 Colinha de atalhos (`ShortcutCheatsheet`)

- Fica no **rodapé do board** (`.board-footer`), alinhada ao canto inferior
  direito, ao lado do botão “+ Nova coluna” (à esquerda). Por estar no fluxo,
  quando expandida reduz a altura da área de colunas em vez de cobrir cards.
- Cabeçalho: título “Colinha de atalhos”, botão **Tutorial** (abre o tutorial
  guiado) e botão de recolher/expandir com `aria-expanded` e
  `aria-controls="cheatsheet-list"`.
- Lista (2 colunas no desktop, 1 no mobile), com 11 comandos:

| Teclas | Ação |
|--------|------|
| `h` / `←` | coluna anterior |
| `l` / `→` | próxima coluna |
| `k` / `↑` | card acima |
| `j` / `↓` | card abaixo |
| `Shift` + `h/l` | mover de coluna |
| `Shift` + `k/j` | reordenar na coluna |
| `c` | criar card |
| `Enter` | abrir card |
| `Ctrl` + `K` | paleta (`⌘K` no Mac) |
| `?` | ajuda completa |
| `Esc` | fechar camada |

- Recolhida, mostra apenas o cabeçalho (barra compacta no canto inferior
  direito). O estado é salvo em `kb-cheatsheet-collapsed` a cada clique.
- Alvos de toque: botões da colinha respeitam `--tap` (44px) em
  `(max-width: 720px), (pointer: coarse)`.
- Em `max-width: 900px` o rodapé empilha: “+ Nova coluna” em cima e a colinha
  embaixo, alinhada à direita; expandida, a colinha ocupa 100% da largura.
- A colinha não é uma camada: não bloqueia atalhos globais nem o foco do card.
- `data-testid`: `cheatsheet`, `cheatsheet-toggle`, `cheatsheet-list`,
  `cheatsheet-item`, `cheatsheet-tutorial`.

### 6.2 Tutorial guiado (`TutorialOverlay`)

**Quando abre**

- Automaticamente ao carregar um board quando `kb-tutorial-v1` não é `'done'`.
- Manualmente pelo botão **Tutorial** da colinha, pelo botão **▶ Tutorial
  guiado** na ajuda (`?`) ou pela ação **Abrir tutorial guiado** na paleta.
- Fechar (concluir, pular, `Esc` ou navegar para outra rota) grava
  `kb-tutorial-v1 = 'done'`.

**Passos (6)**

| # | Título | Alvo destacado | Conteúdo | Teclas |
|---|--------|----------------|----------|--------|
| 1 | Navegue com o teclado | card focado (`[data-testid="card"][data-focused="true"]`) | o anel azul marca o card focado; `h`/`←` e `l`/`→` trocam de coluna; `j`/`↓` e `k`/`↑` andam entre cards | `h` `l` `j` `k` setas |
| 2 | Mova e reordene cards | card focado | `Shift+l`/`Shift+h` movem para a próxima/anterior coluna; `Shift+j`/`Shift+k` reordenam na coluna; se a API falhar, tudo volta | `Shift+l` `Shift+h` `Shift+j` `Shift+k` |
| 3 | Crie um card em segundos | primeiro `[data-testid="add-card-button"]` | `c` abre o campo na coluna focada (ou clique em “+ Adicionar card”); digite e `Enter` | `c` `Enter` |
| 4 | Abra e edite o card | card focado | `Enter` (ou clique/toque) abre o card: título, descrição, prioridade, coluna e exclusão | `Enter` |
| 5 | Paleta de comandos | `[data-testid="open-palette"]` | `Ctrl+K`/`Cmd+K` busca por título ou código, pula para um card, cria outro ou abre a ajuda | `Ctrl+K` |
| 6 | Colinha e ajuda | `[data-testid="cheatsheet"]` | a colinha no canto inferior mostra todos os atalhos; recolha/expanda à vontade; `?` abre a ajuda completa e `Esc` fecha camadas | `?` `Esc` |

**Visual e comportamento**

- Camada modal acima de tudo (`z-index: 70`), com um “catcher” transparente
  que bloqueia cliques no restante da tela; cartão do tutorial em `z-index: 71`.
- Destaque: retângulo com o tamanho do alvo (`+4px` de folga), borda de foco
  (`--focus`, 3px) e `box-shadow` gigante com `--backdrop`, escurecendo o resto
  da tela e deixando o alvo “aceso”.
- O alvo é trazido para a área visível com `scrollIntoView({ block: 'nearest',
  inline: 'nearest' })` antes de medir.
- Posição do cartão: largura `min(460px, 100vw − 24px)`, centralizado na
  horizontal; se o alvo estiver na metade inferior da janela, o cartão vai para
  o topo (`top: 12px`), senão para a base (`bottom: 12px`). Assim o cartão
  nunca cobre o elemento destacado.
- Conteúdo do cartão: contador “Passo X de 6” + bolinhas de progresso
  (`role="dialog"`, `aria-modal="true"`, `aria-labelledby`), título, texto,
  chips de teclas, botões **Pular tutorial** (fantasma), **Anterior** (desabilitado
  no passo 1) e **Próximo** (vira **Concluir** no passo 6).
- Medição recalculada em `resize` da janela e a cada troca de passo (após o
  DOM atualizar).

**Teclado e foco**

- Ao abrir e a cada passo, o foco vai para o botão primário (**Próximo** /
  **Concluir**), então `Enter`/`Espaço` avançam naturalmente.
- No cartão: `ArrowRight` avança, `ArrowLeft` volta, `Tab`/`Shift+Tab` presos
  ao cartão (`trapTabKey`).
- `Esc` é tratado pelo fluxo global de camadas (`close-layer`) → fecha o
  tutorial, grava `kb-tutorial-v1` e o efeito de foco devolve o foco ao card
  ativo. Enquanto o tutorial está aberto, `layerOpen` é verdadeiro e os demais
  atalhos globais ficam bloqueados (inclusive `Ctrl+K`).
- Ao fechar (qualquer motivo), o foco volta ao card/coluna em `focused`.

### 6.3 Integração com camadas existentes

- `layerOpen = paletteOpen || helpOpen || tutorialOpen || editingCardId !== null
  || quickCreateColumnId !== null`.
- Abrir o tutorial fecha paleta, ajuda, modal do card e criação rápida; abrir
  qualquer outra camada não é possível com o tutorial aberto (overlay bloqueia
  mouse e teclado).
- `closeTopLayer()` inclui o tutorial (fecha e marca como visto).
- Navegar para outra rota (`activateRoute`/`resetLayers`) com o tutorial aberto
  fecha e marca como visto.
- O botão **Tutorial** do cartão de ajuda fecha a ajuda e abre o tutorial.
- A paleta ganha a ação **Abrir tutorial guiado** (ícone ▶); o filtro por
  texto continua funcionando (termos: “tutorial”, “guiado”, “tour”,
  “onboarding”).
- **Toast** passa a aparecer no topo central (abaixo da topbar) para não
  disputar espaço com o rodapé/colinha.

### 6.4 Toque / mobile

- Tutorial: o cartão cabe em 390px de largura e é posicionado no topo ou na
  base conforme o alvo; botões com altura mínima de 44px.
- Colinha: recolhida por padrão em `≤ 720px`, exibindo a barra compacta no
  canto inferior direito; expandida, lista em uma coluna e ocupa a largura do
  rodapé.
- Testes existentes em viewport `390×844` pulam o tutorial automático pelo
  botão **Pular tutorial** (alvo ≥ 44px).

## 7. Casos de borda

| Caso | Comportamento |
|------|---------------|
| Primeira visita a um board (sem `kb-tutorial-v1`) | Tutorial abre automaticamente no passo 1, sobre o board já renderizado |
| Visita seguinte / após reload | Tutorial não abre sozinho; `kb-tutorial-v1 === 'done'` |
| Usuário pula, conclui ou pressiona `Esc` | Fecha, grava `kb-tutorial-v1 = 'done'`, foco volta ao card ativo |
| Reload no meio do tutorial (sem fechar) | Chave ainda não gravada → tutorial abre de novo (comportamento desejado) |
| `localStorage` indisponível | Sem erro; tutorial não abre sozinho, colinha usa padrão por viewport |
| Alvo do passo não existe no DOM | Sem destaque (`spotlight = null`); cartão fica centralizado; navegação continua |
| Janela redimensionada com tutorial aberto | Destaque e posição do cartão são recalculados (`resize`) |
| Alvo na metade inferior da tela | Cartão vai para o topo (não cobre o alvo) |
| Alvo na metade superior | Cartão vai para a base |
| `ArrowRight` no último passo | Conclui o tutorial (fecha e marca como visto) |
| `ArrowLeft` no primeiro passo | Permanece no passo 1, botão “Anterior” desabilitado |
| `Tab` no tutorial | Circula apenas entre os botões do cartão |
| `Ctrl+K` com tutorial aberto | Ignorado (camada bloqueia) |
| Colinha recolhida | Mostra só o cabeçalho (título, Tutorial, expandir); lista não vai para o DOM |
| Preferência da colinha após reload | Respeitada via `kb-cheatsheet-collapsed` |
| Viewport ≤ 720px sem preferência salva | Colinha recolhida por padrão |
| Board sem colunas/cards | Tutorial abre mesmo assim; passos com alvo inexistente ficam sem destaque e funcionam |
| Toast enquanto colinha está aberta | Toast aparece no topo, sem sobrepor o rodapé |

## 8. Critérios de aceite

- [x] `ShortcutCheatsheet.svelte` no rodapé do board com os 11 comandos, recolhível, com “Tutorial” e preferência persistida (`cheatsheet`, `cheatsheet-toggle`, `cheatsheet-item` com `data-keys`).
- [x] `TutorialOverlay.svelte` com 6 passos, destaque (spotlight) por cima do elemento real, cartão posicionado no topo/base, contador, bolinhas, Pular/Anterior/Próximo-Concluir, `role="dialog"`, foco no botão primário, `Tab` preso, `→`/`←`, `Esc` via camada global.
- [x] Autoabertura apenas na primeira visita a um board; reabertura via colinha, ajuda (`?`) e paleta (`Ctrl+K` → “Abrir tutorial guiado”).
- [x] Foco restaurado ao card ativo ao fechar o tutorial; demais atalhos bloqueados enquanto aberto.
- [x] Colinha e tutorial em português, acessíveis (ARIA, `aria-expanded`, alvos de 44px no toque), sem cobrir cards do board.
- [x] E2E: helper `openDemoBoard` pula o tutorial automático; novo teste 7 cobre tutorial automático, avanço por botão/setas, `Esc` + restauração de foco, persistência, colinha com 11 itens, recolher/persistir, reabrir e concluir tutorial, e ação na paleta.
- [x] `make lint`, `make test` e `make demo` verdes (E2E 7/7).
- [x] Docs atualizados: esta spec, README, glossário, arquitetura, design system, spec 001 (próxima spec passa a ser `003-sprints-and-backlog.md`), AGENTS/CLAUDE (spec ativa).

## 9. Plano de testes

| Camada | Arquivo | Casos |
|--------|---------|-------|
| E2E Playwright | `e2e/tests/board.spec.ts` | Testes 1–6 existentes com `openDemoBoard` pulando o tutorial; teste 7 novo: tutorial automático (Passo 1 de 6, foco no primário), avanço por clique e `→`, retorno com `←`, `Esc` restaura foco em `KB-1`, reload não reabre, colinha expandida com 11 itens, recolher persiste após reload, reabrir e concluir tutorial (Concluir no passo 6), ação “Abrir tutorial guiado” na paleta |
| Unitário frontend | `frontend/src/__tests__/shortcuts.test.ts` | Inalterado (30 testes) — a lógica de passos é trivial e coberta pelo E2E |
| Backend | — | Nenhuma mudança; suítes existentes continuam iguais |

## 10. Questões abertas e próximos passos

- **Ciclo de vida do ambiente (entregue junto):** `scripts/dev-stack.sh` +
  alvos `make up`, `make down`, `make status`, `make demo-up` e
  `make demo-reset`. Portas ocupadas → erro claro e nada é alterado; `make down`
  só encerra processos do KeyBoard deste repositório (PID + linha de comando +
  diretório de trabalho verificados); `make demo-up` = derruba + zera bancos +
  sobe em segundo plano com board demo novo; `make demo-reset` = derruba + zera
  bancos/logs. Documentado no README e em `docs/architecture.md` §9.
- `003-sprints-and-backlog.md`: Sprints, backlog ordenado entre colunas,
  filtros e busca rápida.
- Possível melhoria futura: animar o spotlight entre alvos e permitir
  “experimentar agora” dentro de cada passo do tutorial.
