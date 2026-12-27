# Sistema de design do KeyBoard

O KeyBoard usa **CSS puro com custom properties**, sem framework de UI. Todos
os tokens e componentes vivem em `frontend/src/app.css`; este documento é a
referência para mantê-los consistentes. O tema padrão é o **escuro**; o tema
claro é ativado com `<html data-theme="light">` (botão no topo, preferência
salva em `localStorage` sob a chave `kb-theme`).

## 1. Princípios visuais

- **Neutro e calmo:** superfícies em ardósia/zinc, texto de alto contraste e
  uma única cor de destaque (azul/índigo). A cor comunica estado (prioridade,
  WIP, foco, erro), não decoração.
- **Foco sempre visível e diferente de hover:** hover muda fundo/borda; foco de
  teclado usa anel azul + barra lateral e o atributo `data-focused="true"`.
- **Densidade com respiro:** cards compactos no desktop para caber mais
  trabalho na tela, mas com alvos de toque de 44px no celular.
- **Movimento discreto:** transições de 140ms em cor/borda/fundo; nada que
  atrapalhe quem prefere menos animação (`prefers-reduced-motion` zera as
  transições).

## 2. Tokens de cor

### Tema escuro (padrão, `:root`)

| Token | Valor | Uso |
|-------|-------|-----|
| `--bg` | `#0a0c12` | fundo da página e de inputs |
| `--bg-elevated` | `#11141d` | topbar, modais, toasts |
| `--surface` | `#151924` | colunas, painéis |
| `--surface-2` | `#1b2030` | cards, formulários inline, tiles |
| `--surface-3` | `#242b3d` | hover de card, pills, badges neutros |
| `--border` | `#2a3244` | bordas padrão |
| `--border-strong` | `#3d4860` | hover, separadores fortes, `kbd` |
| `--text` | `#e9edf5` | texto principal |
| `--text-muted` | `#a3adc0` | texto secundário |
| `--text-faint` | `#7d889d` | metadados, placeholders, códigos |
| `--accent` | `#8aa4ff` | destaque, links, coluna em drop |
| `--accent-strong` | `#6b8bff` | hover de botão primário |
| `--accent-contrast` | `#0a0c12` | texto sobre `--accent` |
| `--accent-soft` | `rgba(138, 164, 255, 0.16)` | fundos suaves de destaque |
| `--focus` | `#9db8ff` | anel de foco |
| `--focus-ring` | `rgba(138, 164, 255, 0.35)` | halo do foco |
| `--danger` / `--danger-strong` | `#ff7a7a` / `#ff5c5c` | erros, exclusão |
| `--danger-soft` | `rgba(255, 122, 122, 0.14)` | fundo de erro/aviso |
| `--warning` / `--warning-soft` | `#f6c453` / `rgba(246, 196, 83, 0.16)` | WIP excedido |
| `--success` / `--success-soft` | `#5fd99a` / `rgba(95, 217, 154, 0.16)` | toasts de sucesso |
| `--backdrop` | `rgba(4, 6, 10, 0.72)` | fundo atrás de modais |

### Tema claro (`[data-theme='light']`)

| Token | Valor |
|-------|-------|
| `--bg` | `#f2f4f9` |
| `--bg-elevated` | `#ffffff` |
| `--surface` | `#ffffff` |
| `--surface-2` | `#f1f4fa` |
| `--surface-3` | `#e4e9f3` |
| `--border` / `--border-strong` | `#d2d9e6` / `#a9b5ca` |
| `--text` / `--text-muted` / `--text-faint` | `#141823` / `#47546b` / `#5f6d85` |
| `--accent` / `--accent-strong` | `#2f4fc4` / `#243ea3` |
| `--accent-contrast` | `#ffffff` |
| `--focus` / `--focus-ring` | `#2440b0` / `rgba(36, 64, 176, 0.28)` |
| `--danger` / `--danger-strong` | `#b82525` / `#9c1c1c` |
| `--warning` / `--warning-soft` | `#7c4a00` / `rgba(180, 110, 0, 0.14)` |
| `--success` / `--success-soft` | `#17683f` / `rgba(23, 104, 63, 0.12)` |
| `--backdrop` | `rgba(20, 24, 35, 0.45)` |

Combinações de texto/fundo foram escolhidas para ficar próximas ou acima de
4.5:1 (WCAG AA) nos dois temas — por exemplo `--text-muted` sobre `--surface`
no escuro e `--text-faint` sobre `--surface` no claro. Ao ajustar cores, confira
contraste com um verificador (ex.: WebAIM Contrast Checker) nos dois temas.

## 3. Tipografia

- **Stack:** `--font-sans`: `system-ui, -apple-system, 'Segoe UI', Roboto,
  'Helvetica Neue', Arial, sans-serif`; `--font-mono`: `ui-monospace,
  'SFMono-Regular', 'Cascadia Code', Consolas, 'Liberation Mono', monospace`.
- **Base:** `16px` (`--text-md`), entrelinha `1.5`, `-webkit-font-smoothing:
  antialiased`.

| Token | Tamanho | Uso típico |
|-------|---------|------------|
| `--text-xs` | `0.75rem` (12px) | códigos de card, metadados, `kbd`, badging |
| `--text-sm` | `0.875rem` (14px) | corpo de cards, botões, campos, títulos de coluna |
| `--text-md` | `1rem` (16px) | base, inputs de paleta, botões de ícone no toque |
| `--text-lg` | `1.125rem` (18px) | títulos de painel/modal, texto de destaque |
| `--text-xl` | `1.375rem` | reservado para títulos maiores |
| `--text-2xl` | `clamp(1.85rem, 4.5vw, 2.65rem)` | headline da home |

Títulos de coluna usam `--text-sm`, caixa alta, `letter-spacing: 0.04em` e
`--text-muted` (o nome é contexto, os cards são o conteúdo). Headlines usam
`letter-spacing: -0.03em` e peso 800.

## 4. Grid de espaçamento e formas

Base de **4px**:

| Token | Valor | | Token | Valor |
|-------|-------|-|-------|-------|
| `--space-1` | 4px | | `--space-5` | 20px |
| `--space-2` | 8px | | `--space-6` | 24px |
| `--space-3` | 12px | | `--space-8` | 32px |
| `--space-4` | 16px | | `--space-10` | 40px |

- Raios: `--radius-sm` 6px (badges, `kbd`, botões de ícone), `--radius-md`
  10px (cards, botões, inputs), `--radius-lg` 14px (colunas, modais, painéis),
  `--radius-pill` 999px (pills, toasts).
- Sombras: `--shadow-sm` (painéis/colunas), `--shadow-md` (toast), `--shadow-lg`
  (modais).
- Alturas fixas: `--topbar-height` 56px (desktop) e 56px (mobile, com rótulos
  escondidos); `--tap` 44px (alvo mínimo de toque).
- Larguras: coluna `min(320px, 86vw)`; modal `min(560px, 100%)`; paleta
  `min(640px, 100%)`; `home` `max-width: 1080px`.

## 5. Prioridades

Cada prioridade tem par `fg/bg` por tema e é renderizada como pill em caixa
alta com `data-priority`:

| Prioridade | API | Rótulo (pt-BR) | Escuro (fg / bg) | Claro (fg / bg) |
|------------|-----|----------------|------------------|-----------------|
| Baixa | `low` | Baixa | `#a9b4c8` / `rgba(169,180,200,.14)` | `#47546b` / `rgba(71,84,107,.10)` |
| Média | `medium` | Média | `#8fb4ff` / `rgba(143,180,255,.16)` | `#243ea3` / `rgba(47,79,196,.10)` |
| Alta | `high` | Alta | `#f8b85c` / `rgba(248,184,92,.16)` | `#7c4300` / `rgba(170,95,0,.13)` |
| Urgente | `urgent` | Urgente | `#ff8a8a` / `rgba(255,138,138,.18)` + borda `rgba(255,138,138,.45)` | `#a51c1c` / `rgba(184,37,37,.10)` + borda `rgba(184,37,37,.35)` |

A prioridade `urgent` é a única com borda, para se destacar mesmo em uma
varredura rápida. Nunca use apenas cor para transmitir prioridade: o rótulo
textual está sempre presente.

## 6. Estados de WIP

O cabeçalho da coluna mostra `contagem/limite` quando `wip_limit != null`:

- **Normal** (`count ≤ wip_limit`): pill neutro (`--surface-3` /
  `--text-muted`), ex.: `2/3`, `role="status"`.
- **Excedido** (`count > wip_limit`): `data-wip-exceeded="true"` na coluna,
  pill âmbar (`--warning-soft` / `--warning`, negrito) com `⚠` e o texto
  “limite excedido”; a coluna ganha borda `--warning` e o cabeçalho recebe
  fundo `--warning-soft`. O `aria-label` anuncia “Limite de WIP excedido: X de
  Y”.
- O limite **não bloqueia** a movimentação: é um aviso visual e acessível.
  Colunas sem limite não exibem pill.
- Limite válido pela API: inteiro entre 1 e 999; vazio no editor de coluna
  remove o limite (`wip_limit: null`).

## 7. Foco, hover e camadas

- **Foco global:** `:focus-visible { outline: 2px solid var(--focus);
  outline-offset: 2px; }` para botões, links e controles comuns. Campos trocam
  o outline por `border-color: var(--focus)` + `box-shadow: 0 0 0 3px
  var(--focus-ring)`.
- **Card focado:** `[data-focused="true"]` aplica borda `--focus`, halo
  `0 0 0 2px var(--focus-ring)`, fundo `--surface-3` e uma barra vertical de
  3px à esquerda (`::before`). O hover é apenas `--surface-3` + borda
  `--border-strong` — sem halo nem barra. Os dois estados nunca se confundem.
- **Coluna focada** (quando o foco está no cabeçalho, p.ex. coluna vazia):
  borda `--focus`, halo e cabeçalho com `--accent-soft`.
- **Drop em andamento:** `.column.drag-over` usa borda `--accent` + halo suave;
  o card arrastado fica com opacidade 0.45.
- **Modais/paleta/ajuda:** backdrop escuro (ou claro) cobrindo a tela, foco
  preso por `trapTabKey`, `Esc` fecha e o foco volta ao card ativo. No
  celular, os modais ancoram na parte inferior (`align-items: flex-end`).
- **Tutorial guiado:** o alvo “aceso” recebe um anel de 3px em `--focus` e o
  resto da tela é escurecido por `--backdrop`; o cartão do tutorial usa
  `--bg-elevated`, borda `--border-strong` e `--shadow-lg`. Os pontinhos de
  progresso usam `--border-strong` (inativo) e `--accent` (ativo), com
  `transform: scale(1.2)` no ativo.
- **Colinha:** superfície `--surface` com borda `--border`, `kbd` compacto
  (`0.6875rem`) e texto `--text-muted` em `--text-xs`; o título usa caixa alta
  com `letter-spacing: 0.06em`. Em `≤ 900px` o rodapé empilha (botão de nova
  coluna em cima, colinha embaixo à direita; expandida ocupa 100% da largura e
  vira uma coluna). Em `≤ 720px` os botões da colinha respeitam `--tap`.

## 8. Componentes

| Componente | Classes principais | Notas |
|------------|--------------------|-------|
| Botões | `.button`, `--primary`, `--ghost`, `--danger`, `--danger-ghost`, `--small` | altura mínima 36px (32px small); 44px no toque; `:active` desloca 1px |
| Ícone | `.icon-button` | 32×32 no desktop, 44×44 no toque; sempre com `aria-label` |
| Campos | `.field`, `.field-row`, `.checkbox-field`, `.form-error` | rótulo em cima, erro em `--danger` com `role="alert"` |
| Coluna | `.column`, `.column-header`, `.column-heading`, `.column-title`, `.count-pill`, `.wip-badge`, `.column-cards`, `.column-empty` | `section` com `aria-label="Coluna {nome}"` e `tabindex="-1"` |
| Card | `.card`, `.card-main`, `.card-topline`, `.card-code`, `.priority-badge`, `.card-title`, `.card-description`, `.card-actions`, `.card-move` | `article` arrastável; corpo é um `<button class="card-main">`; descrição limitada a 2 linhas |
| Editor de coluna | `.column-editor`, `.column-editor-actions` | inline no topo dos cards; `Esc` cancela e devolve o foco à coluna |
| Criação rápida | `.quick-create`, `.quick-create-actions`, `.add-card-button` | formulário inline no rodapé da coluna; `Enter` envia |
| Colunas do board | `.board-view`, `.board-columns`, `.column-slot`, `.add-column`, `.add-column-form`, `.empty-board` | `.board-columns` rola na horizontal; `scroll-snap` |
| Modais | `.modal-layer`, `.modal-backdrop`, `.modal`, `.modal-header`, `.modal-body`, `.modal-actions`, `.spacer`, `.confirm-delete` | backdrop é um `<button>` fora da armadilha de foco |
| Paleta | `.palette`, `.palette-search`, `.palette-results`, `.palette-item`, `.palette-item-body`, `.palette-empty`, `.palette-footer` | item ativo via `data-active="true"`, `role="option"` |
| Ajuda | `.shortcuts`, `.shortcuts-body`, `.shortcut-group`, `.shortcut-row`, `.shortcut-keys`, `.shortcut-tips` | grupos Navegação / Cards / Camadas + dicas de mouse/toque |
| Home | `.home`, `.hero`, `.eyebrow`, `.hero-keys`, `.home-grid`, `.panel`, `.board-list`, `.board-tile` | lista de boards + formulário de criação |
| Colinha | `.cheatsheet`, `.cheatsheet-header`, `.cheatsheet-title`, `.cheatsheet-list`, `.cheatsheet-item`, `.cheatsheet-keys`, `.cheatsheet-desc` | rodapé direito do board; 11 atalhos em 2 colunas (1 no mobile); recolhível (`data-expanded`), nunca cobre cards |
| Tutorial | `.tutorial-layer`, `.tutorial-catcher`, `.tutorial-spotlight`, `.tutorial-card`, `.tutorial-meta`, `.tutorial-dots`, `.tutorial-dot`, `.tutorial-title`, `.tutorial-text`, `.tutorial-keys`, `.tutorial-actions` | camada `z-index: 70`; spotlight com borda `--focus` + `box-shadow` `--backdrop`; cartão em `top`/`bottom: 12px` conforme o alvo; usa os mesmos botões e `kbd` |
| Toast | `.toast`, `--error`, `--success` | fixo no topo central (abaixo da topbar, `z-index: 80`), `role="status"`, some em 4s |

Exclusões de confirmação (excluir card, excluir coluna) são em dois cliques:
o botão de perigo vira “Confirmar exclusão” + “Cancelar”, sem `window.confirm`.

## 9. Toque e responsividade

Breakpoints e regras:

- `@media (max-width: 720px), (pointer: coarse)`: `.button`, `.button--small`,
  `.icon-button`, `.card-move`, `.add-card-button`, `.add-column-button`,
  `.board-tile` e `.palette-item` têm altura mínima `--tap` (44px); campos
  têm `min-height: 44px` e `font-size: 16px`; checkbox 22px.
- `@media (max-width: 720px)`:
  - topbar com 56px, rótulos `.btn-label` e `.tagline` escondidos (os botões
    continuam com `aria-label`), `kbd-hint` do topo oculto;
  - `.board-columns` com `scroll-snap-type: x mandatory`, `scroll-padding-left`
    e colunas `min(86vw, 360px)` com `scroll-snap-align: start`;
  - `.home-grid` e `.field-row` em uma coluna;
  - modais ocupam 100% da largura, ancorados embaixo (altura máxima
    `90dvh`), linhas de atalhos empilhadas;
  - botões de ação do modal continuam com 44px de altura.
- `@media (prefers-reduced-motion: reduce)`: transições e animações
  praticamente zeradas.

## 10. Acessibilidade

- HTML semântico primeiro (`header`, `main`, `section`, `article`, `button`,
  `form`, `label`); `div` clicável não é usado.
- Foco de teclado sempre visível; `data-focused="true"` no card/coluna ativa;
  foco restaurado ao fechar qualquer camada.
- Modais: `role="dialog"`, `aria-modal="true"`, `aria-labelledby` (ou
  `aria-label`), `tabindex="-1"`, foco inicial no primeiro campo/botão e
  `Tab`/`Shift+Tab` presos dentro do diálogo.
- Paleta: input `role="combobox"` com `aria-controls`,
  `aria-activedescendant` e `aria-expanded`; resultados em `role="listbox"` /
  `role="option"` com `aria-selected`.
- Mensagens dinâmicas: toasts e avisos de WIP usam `role="status"`; erros de
  formulário usam `role="alert"`.
- Contraste: manter os pares documentados na seção 2; não usar `--text-faint`
  para texto essencial em fundos claros sem conferir.
- Textos longos: títulos de card e nomes de coluna quebram linha
  (`overflow-wrap: anywhere`); descrições truncam em 2 linhas com
  `-webkit-line-clamp`; o texto completo continua acessível no modal e no
  `aria-label`.

## 11. Como estender

1. Novas cores/estados entram como tokens nos dois temas (`:root` e
   `[data-theme='light']`) e são documentados aqui.
2. Use os tokens de espaço e raio existentes; evite valores mágicos.
3. Qualquer novo controle interativo precisa de: foco visível, `aria-label`
   quando for só ícone, alvo de 44px no toque e equivalente por teclado.
4. Estilos ficam em `app.css` (sem `<style>` nos componentes) para manter um
   único lugar de verdade e evitar seletores não usados.
