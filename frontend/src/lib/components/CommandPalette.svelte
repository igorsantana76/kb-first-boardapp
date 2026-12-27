<script lang="ts">
  import { onMount, tick } from 'svelte';

  import { PRIORITY_LABELS, type Card, type ColumnDetail } from '../api/types';
  import { trapTabKey } from '../keyboard/shortcuts';

  type PaletteItem =
    | { kind: 'card'; id: string; card: Card; columnName: string }
    | {
        kind: 'action';
        id: string;
        action: 'create' | 'tutorial' | 'help';
        label: string;
        hint: string;
      };

  interface Props {
    columns: ColumnDetail[];
    focusedColumnName: string;
    onClose: () => void;
    onSelectCard: (card: Card) => void;
    onCreateCard: () => void;
    onOpenTutorial: () => void;
    onOpenHelp: () => void;
  }

  let {
    columns,
    focusedColumnName,
    onClose,
    onSelectCard,
    onCreateCard,
    onOpenTutorial,
    onOpenHelp,
  }: Props = $props();

  let query = $state('');
  let activeIndex = $state(0);
  let inputElement = $state<HTMLInputElement>();
  let dialogElement = $state<HTMLDivElement>();
  let resultsElement = $state<HTMLUListElement>();

  const cards = $derived(
    columns.flatMap((column) => column.cards.map((card) => ({ card, columnName: column.name }))),
  );

  const items = $derived(buildItems(cards, query, focusedColumnName));
  const highlightedIndex = $derived(
    items.length === 0 ? -1 : Math.min(activeIndex, items.length - 1),
  );

  function buildItems(
    cardList: { card: Card; columnName: string }[],
    rawQuery: string,
    columnName: string,
  ): PaletteItem[] {
    const needle = rawQuery.trim().toLowerCase();

    const cardItems: PaletteItem[] = cardList
      .filter(
        ({ card }) =>
          !needle ||
          card.title.toLowerCase().includes(needle) ||
          card.code.toLowerCase().includes(needle),
      )
      .slice(0, 30)
      .map(({ card, columnName: cardColumn }) => ({
        kind: 'card',
        id: `card-${card.id}`,
        card,
        columnName: cardColumn,
      }));

    const actionDefs = [
      {
        action: 'create' as const,
        label: `Criar card em “${columnName || 'coluna focada'}”`,
        hint: 'c',
        terms: ['criar', 'novo', 'card', 'create', 'new'],
      },
      {
        action: 'tutorial' as const,
        label: 'Abrir tutorial guiado',
        hint: '▶',
        terms: ['tutorial', 'guiado', 'tour', 'onboarding'],
      },
      {
        action: 'help' as const,
        label: 'Abrir ajuda de atalhos',
        hint: '?',
        terms: ['ajuda', 'atalhos', 'teclado', 'help', 'shortcuts', '?'],
      },
    ];

    const actionItems: PaletteItem[] = [];
    for (const definition of actionDefs) {
      const haystack = `${definition.label} ${definition.terms.join(' ')}`.toLowerCase();
      const matches =
        !needle ||
        haystack.includes(needle) ||
        definition.terms.some((term) => term.startsWith(needle));
      if (matches) {
        actionItems.push({
          kind: 'action',
          id: `action-${definition.action}`,
          action: definition.action,
          label: definition.label,
          hint: definition.hint,
        });
      }
    }

    return [...cardItems, ...actionItems];
  }

  onMount(() => {
    inputElement?.focus();
  });

  function scrollHighlightedIntoView() {
    const active = resultsElement?.querySelector<HTMLElement>('[data-active="true"]');
    active?.scrollIntoView({ block: 'nearest' });
  }

  function moveHighlight(delta: number) {
    if (items.length === 0) return;
    activeIndex = (highlightedIndex + delta + items.length) % items.length;
    void tick().then(scrollHighlightedIntoView);
  }

  function choose(item: PaletteItem) {
    if (item.kind === 'card') {
      onSelectCard(item.card);
    } else if (item.action === 'create') {
      onCreateCard();
    } else if (item.action === 'tutorial') {
      onOpenTutorial();
    } else {
      onOpenHelp();
    }
  }

  function handleInputKeydown(event: KeyboardEvent) {
    if (event.key === 'ArrowDown') {
      event.preventDefault();
      moveHighlight(1);
    } else if (event.key === 'ArrowUp') {
      event.preventDefault();
      moveHighlight(-1);
    } else if (event.key === 'Enter') {
      event.preventDefault();
      const item = items[highlightedIndex];
      if (item) choose(item);
    }
  }

  function handleDialogKeydown(event: KeyboardEvent) {
    trapTabKey(dialogElement, event);
  }
</script>

<div class="modal-layer modal-layer--top">
  <button
    type="button"
    class="modal-backdrop"
    aria-label="Fechar paleta de comandos"
    tabindex="-1"
    onclick={onClose}
  ></button>

  <div
    class="modal palette"
    role="dialog"
    aria-modal="true"
    aria-label="Paleta de comandos"
    tabindex="-1"
    bind:this={dialogElement}
    onkeydown={handleDialogKeydown}
    data-testid="command-palette"
  >
    <div class="palette-search">
      <span class="palette-search-icon" aria-hidden="true">⌕</span>
      <input
        bind:this={inputElement}
        bind:value={query}
        oninput={() => {
          activeIndex = 0;
        }}
        onkeydown={handleInputKeydown}
        type="text"
        placeholder="Buscar por título ou código (ex.: KB-4)…"
        role="combobox"
        aria-expanded="true"
        aria-controls="palette-results"
        aria-autocomplete="list"
        aria-activedescendant={highlightedIndex >= 0 ? `palette-option-${highlightedIndex}` : undefined}
        aria-label="Buscar cards e ações"
        autocomplete="off"
        spellcheck="false"
        data-testid="palette-input"
      />
      <kbd class="kbd-hint">Esc</kbd>
    </div>

    <ul
      class="palette-results"
      id="palette-results"
      role="listbox"
      aria-label="Resultados"
      bind:this={resultsElement}
    >
      {#each items as item, index (item.id)}
        <li role="none">
          <button
            type="button"
            role="option"
            id={`palette-option-${index}`}
            aria-selected={index === highlightedIndex}
            data-active={index === highlightedIndex ? 'true' : 'false'}
            data-testid="palette-item"
            data-kind={item.kind}
            data-card-code={item.kind === 'card' ? item.card.code : undefined}
            class="palette-item"
            onclick={() => choose(item)}
            onmouseenter={() => {
              activeIndex = index;
            }}
          >
            {#if item.kind === 'card'}
              <span class="card-code">{item.card.code}</span>
              <span class="palette-item-body">
                <span class="palette-item-title">{item.card.title}</span>
                <span class="palette-item-meta">
                  {item.columnName} · {PRIORITY_LABELS[item.card.priority]}
                </span>
              </span>
              <kbd class="kbd-hint">↵</kbd>
            {:else}
              <span class="palette-item-icon" aria-hidden="true">
                {item.action === 'create' ? '+' : item.action === 'tutorial' ? '▶' : '?'}
              </span>
              <span class="palette-item-body">
                <span class="palette-item-title">{item.label}</span>
                <span class="palette-item-meta">Ação</span>
              </span>
              <kbd class="kbd-hint">{item.hint}</kbd>
            {/if}
          </button>
        </li>
      {/each}

      {#if items.length === 0}
        <li class="palette-empty">Nenhum card ou ação encontrado para “{query}”.</li>
      {/if}
    </ul>

    <footer class="palette-footer">
      <span><kbd>↑</kbd><kbd>↓</kbd> navegar</span>
      <span><kbd>Enter</kbd> selecionar</span>
      <span><kbd>Esc</kbd> fechar</span>
    </footer>
  </div>
</div>
