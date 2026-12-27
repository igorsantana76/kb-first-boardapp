# Linguagem ubíqua (EN ↔ PT)

Glossário do domínio do KeyBoard. **Código e API falam inglês** (nomes de
tabelas, campos JSON, rotas, tipos, funções); **documentação e interface falam
português**. Quando um termo é usado em inglês na UI (ex.: *Board*, *Backlog*,
*Sprint*, *card*), ele aparece assim mesmo — a tabela indica a forma preferida
em cada contexto para não criarmos sinônimos desnecessários.

## Termos centrais

| English (código / API) | Português (docs / UI) | Definição | Onde aparece |
|------------------------|------------------------|-----------|--------------|
| **Board** | Board (Quadro) | Espaço de trabalho com um nome e um prefixo; contém colunas e cards. Na UI, “Board” é mantido em inglês (ex.: “Seus boards”, “Novo board”). Em textos explicativos, “quadro” pode aparecer como sinônimo. | `boards`, `/api/boards`, tela inicial |
| **Column** | Coluna | Etapa do fluxo do board (ex.: Backlog, To Do, In Progress, Done). Tem ordem (`position`) e limite opcional de WIP. | `columns`, `/api/boards/{id}/columns`, “Coluna” |
| **Card** | Card | Item de trabalho dentro de uma coluna. Tem código, título, descrição, prioridade e posição. “Card” é usado no singular e no plural (“cards”). | `cards`, `/api/cards/{id}`, UI em geral |
| **Card code** | Código do card | Identificador legível sequencial por board: `{key_prefix}-{n}` (ex.: `KB-1`). Único em todo o banco; nunca é reutilizado depois de excluir um card. | `cards.code`, `/api/cards/{id}`, badge do card |
| **Key prefix** | Prefixo (dos cards) | Até 6 caracteres alfanuméricos em maiúsculas que iniciam os códigos dos cards (ex.: `KB`). Se não for informado na criação do board, é derivado do nome. | `boards.key_prefix`, `key_prefix`, badge no topo |
| **Position** | Posição | Número real (`f64`) que ordena colunas no board e cards dentro de uma coluna. Usa indexação fracionária (passo 1000; ponto médio entre vizinhos). | `position` em `columns` e `cards`, `POST .../move` |
| **Move** | Mover | Trocar um card de coluna e/ou de posição. Uma única operação (`MoveCard`: `target_column_id` + `position`) cobre mover entre colunas e reordenar na mesma coluna. | `POST /api/cards/{id}/move`, `moveCard` (frontend) |
| **Reorder** | Reordenar | Mover um card dentro da **mesma** coluna (também é um `Move` com a própria coluna como destino). No teclado: `Shift+j`/`Shift+k`; no mouse: arrastar sobre outro card. | `Shift+j/k`, arrastar e soltar |
| **WIP Limit** | Limite de WIP | Número máximo desejado de cards em andamento em uma coluna (`1..999`). É um **aviso**, não um bloqueio: ultrapassar marca a coluna como “limite excedido”. | `columns.wip_limit`, pill `2/3`, “Limite de WIP” |
| **WIP exceeded** | Limite de WIP excedido | Estado visual quando `card count > wip_limit` (`data-wip-exceeded="true"`, aviso âmbar). | cabeçalho da coluna, editor de coluna |
| **Backlog** | Backlog | Coluna padrão que guarda o que ainda não foi puxado para a sprint/execução. Mantido em inglês na UI. | coluna padrão, seed |
| **To Do** | To Do | Coluna padrão do que está pronto para começar. Mantido em inglês na UI. | coluna padrão, seed |
| **In Progress** | In Progress (Em andamento) | Coluna padrão do que está em execução; no seed tem `wip_limit = 3`. Na UI usa-se “In Progress”. | coluna padrão, seed |
| **Done** | Done (Concluído) | Coluna padrão do que foi concluído. Na UI usa-se “Done”. | coluna padrão, seed |
| **Sprint** | Sprint | Ciclo curto de trabalho planejado (conceito Scrum). Ainda **não** implementado como entidade; tema da próxima spec (`003-sprints-and-backlog.md`). | glossário, roadmap |
| **Priority** | Prioridade | Urgência relativa de um card: `low` (Baixa), `medium` (Média, padrão), `high` (Alta), `urgent` (Urgente). | `cards.priority`, badge no card, select no modal |
| **Board key** | Prefixo do board | Ver *Key prefix*. | — |
| **Default columns** | Colunas padrão | `Backlog`, `To Do`, `In Progress`, `Done`, criadas automaticamente ao criar um board com `with_default_columns: true` (padrão). | `POST /api/boards`, tela inicial |
| **Seed / demo seed** | Seed / dados de demonstração | Board “KeyBoard MVP” (prefixo `KB`) com 4 colunas e 8 cards (`KB-1` a `KB-8`), criado de forma **idempotente** quando `SEED_DEMO=true`. | `backend/src/seed.rs`, `make demo` |
| **Focus** | Foco | Card ou coluna atualmente selecionado pelo teclado. Estado `{ columnId, cardId \| null }`; `cardId: null` significa o cabeçalho da coluna (coluna vazia). | `focused`, `data-focused="true"` |
| **Focused card** | Card focado | Card que recebe o anel de foco e sobre o qual os atalhos de ação (`Enter`, `Shift+h/l/j/k`) atuam. | `[data-focused="true"]` |
| **Focus ring** | Anel de foco | Contorno visual azul + barra lateral que indica o foco de teclado, distinto do hover. | CSS `[data-focused='true']`, `--focus` |
| **Focus trap** | Armadilha de foco | Enquanto um modal/paleta está aberto, `Tab`/`Shift+Tab` circulam apenas dentro dele. | `trapTabKey` em `shortcuts.ts` |
| **Focus restoration** | Restauração de foco | Ao fechar uma camada, o foco (estado e DOM) volta ao card ativo. | `Esc`, efeito de foco em `App.svelte` |
| **Layer** | Camada | Qualquer sobreposição que captura o teclado: `CardModal`, `CommandPalette`, `ShortcutHelpModal` ou o campo inline de criação rápida. `layerOpen` bloqueia atalhos globais (exceto `Esc`). | `layerOpen`, `close-layer` |
| **Quick create** | Criação rápida | Campo inline aberto com `c` (ou botão “+ Adicionar card”) na coluna focada; `Enter` cria, `Esc` cancela. | `quick-create`, `quickCreateColumnId` |
| **Card Modal** | Modal do card | Diálogo para editar título, descrição, prioridade e coluna (mover na hora) ou excluir o card (com confirmação em dois cliques). | `CardModal.svelte`, `data-testid="card-modal"` |
| **Command Palette** | Paleta de comandos | Diálogo aberto com `Ctrl+K`/`Cmd+K`: filtra cards por título ou código, permite pular para um card, criar um card na coluna focada ou abrir a ajuda. | `CommandPalette.svelte`, `resolveShortcut` |
| **Shortcut help** | Ajuda de atalhos | Modal aberto com `?` listando os atalhos e dicas de mouse/toque. Tem também o botão “Tutorial guiado”. | `ShortcutHelpModal.svelte` |
| **Cheat sheet** | Colinha de atalhos | Referência compacta e sempre visível no canto inferior direito do board (rodapé), com os 11 comandos; recolhível, com preferência em `kb-cheatsheet-collapsed`. Não é uma camada. | `ShortcutCheatsheet.svelte`, “Colinha de atalhos” |
| **Guided tutorial** | Tutorial guiado | Tour de 6 passos que destaca elementos reais da tela (spotlight) e explica o fluxo básico; abre sozinho na primeira visita ao board (`kb-tutorial-v1`) e pode ser reaberto pela colinha, ajuda ou paleta. | `TutorialOverlay.svelte`, “Tutorial”, `tutorialOpen` |
| **Spotlight** | Destaque | Retângulo que acompanha o elemento real apontado pelo passo do tutorial, com o resto da tela escurecido. | `.tutorial-spotlight` |
| **Shortcut** | Atalho | Combinação de teclas resolvida por `resolveShortcut`. Atalhos globais são ignorados em campos editáveis, exceto `Esc`. | `src/lib/keyboard/shortcuts.ts` |
| **Editable target** | Alvo editável | `input`, `textarea`, `select` ou `contenteditable` — onde a digitação tem prioridade sobre atalhos. | `isEditableTarget` |
| **Toast** | Toast / aviso | Mensagem temporária (`role="status"`) no rodapé da tela para sucesso, informação ou erro (ex.: rollback de movimento). | `.toast`, `data-testid="toast"` |
| **Optimistic update** | Atualização otimista | Aplicar a mudança na tela antes da resposta da API e desfazer (rollback) com aviso se a chamada falhar. Usado em mover/reordenar. | `moveCard` em `App.svelte` |
| **Rollback** | Rollback / desfazer | Restaurar o estado anterior (snapshots) quando uma atualização otimista falha. | `moveCard`, `sourceSnapshot` |
| **Drag and drop** | Arrastar e soltar | Movimento com mouse via HTML5 DnD; soltar na metade superior/inferior de um card insere antes/depois; soltar no fundo da coluna acrescenta ao fim. | `Column.svelte`, `CardItem.svelte` |
| **Card grid / focus grid** | Grade de foco | Modelo linha × coluna do foco do teclado; linha `-1` é o cabeçalho da coluna. | `targetRowForColumn`, `rowAfterVerticalMove` |
| **Fractional positioning** | Posicionamento fracionário | Esquema de posições `f64` com passo 1000 e pontos médios para inserir entre vizinhos sem reescrever outras linhas. | `domain/positioning.rs`, `computePosition` |
| **Precision exhausted** | Precisão esgotada | Não existe `f64` estritamente entre dois vizinhos (ou além do limite); a operação é recusada até haver rebalanceamento. | `PositioningError::PrecisionExhausted` |
| **Rebalance** | Rebalanceamento | Redistribuir posições (ex.: 1000, 2000, 3000…) quando a precisão se esgota. Ainda não implementado. | roadmap |
| **Vertical slice** | Fatia vertical | Entrega ponta a ponta (spec + banco + API + UI + testes + docs) de um recorte funcional. A 001 é boards/colunas/cards. | `docs/specs/001-...` |
| **Spec** | Spec / especificação | Documento em `docs/specs/NNN-nome.md` que precede a implementação (SDD). | `docs/specs/` |
| **SDD** | SDD (Spec-Driven Development) | Metodologia: especificar antes de codar; sem schema/rota “de surpresa”. | `AGENTS.md`, README |
| **Envelope (error envelope)** | Envelope de erro | Formato único de erro: `{ "error": { "code", "message" } }`. | `error.rs`, README |
| **Utoipa / OpenAPI / Scalar** | (nomes próprios) | Crates que geram o documento OpenAPI 3.1 e a UI interativa em `/scalar`. | `routes/mod.rs` |
| **WAL** | WAL (Write-Ahead Log) | Modo de journal do SQLite que permite leitores concorrentes com um escritor. | `db.rs`, `docs/architecture.md` |

## Regras de nomenclatura

- **Campos JSON e colunas SQL** usam `snake_case` em inglês: `board_id`,
  `column_id`, `key_prefix`, `wip_limit`, `created_at`, `target_column_id`.
- **Prioridades** são sempre os literais minúsculos `low`, `medium`, `high`,
  `urgent` na API; na UI aparecem como Baixa, Média, Alta, Urgente.
- **Rotas** são substantivos no plural em inglês (`/api/boards`,
  `/api/columns/{column_id}/cards`, `/api/cards/{card_id}/move`).
- **Códigos de erro da API** (inglês): `bad_request`, `not_found`, `conflict`,
  `internal_error`.
- **Textos da UI** (português): “Adicionar card”, “Nova coluna”, “Editar card”,
  “Excluir”, “Confirmar exclusão”, “Limite de WIP”, “limite excedido”,
  “Paleta”, “Atalhos”, “Claro”/“Escuro”, “Carregando…”, “Criar board”.
- **Termos mantidos em inglês na UI**: Board, Backlog, To Do, In Progress,
  Done, Sprint, WIP, card/cards. Não traduza “card” para “cartão” nem “board”
  para “quadro” em rótulos; use “quadro” apenas em texto explicativo.
- **Datas** são exibidas em `pt-BR` (`Intl.DateTimeFormat`), mas trafegam e são
  armazenadas em RFC 3339 UTC.
