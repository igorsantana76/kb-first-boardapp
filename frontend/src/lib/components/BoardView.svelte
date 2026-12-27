<script lang="ts">
  import { tick } from 'svelte';

  import type { BoardDetail, UpdateColumnPayload } from '../api/types';
  import type { FocusTarget } from '../keyboard/shortcuts';
  import Column from './Column.svelte';
  import ShortcutCheatsheet from './ShortcutCheatsheet.svelte';

  interface Props {
    board: BoardDetail;
    focused: FocusTarget | null;
    quickCreateColumnId: string | null;
    draggingCardId: string | null;
    onFocusCard: (columnId: string, cardId: string) => void;
    onOpenCard: (cardId: string) => void;
    onOpenQuickCreate: (columnId: string) => void;
    onCancelQuickCreate: () => void;
    onSubmitQuickCreate: (columnId: string, title: string) => Promise<boolean>;
    onMoveCardBy: (cardId: string, direction: -1 | 1) => void;
    onDragStartCard: (cardId: string) => void;
    onDragEndCard: () => void;
    onDropCard: (cardId: string, targetColumnId: string, rawIndex: number) => void;
    onCreateColumn: (name: string, wipLimit: number | null) => Promise<boolean>;
    onUpdateColumn: (columnId: string, patch: UpdateColumnPayload) => Promise<boolean>;
    onDeleteColumn: (columnId: string) => Promise<boolean>;
    onStartTutorial: () => void;
  }

  let {
    board,
    focused,
    quickCreateColumnId,
    draggingCardId,
    onFocusCard,
    onOpenCard,
    onOpenQuickCreate,
    onCancelQuickCreate,
    onSubmitQuickCreate,
    onMoveCardBy,
    onDragStartCard,
    onDragEndCard,
    onDropCard,
    onCreateColumn,
    onUpdateColumn,
    onDeleteColumn,
    onStartTutorial,
  }: Props = $props();

  let addingColumn = $state(false);
  let columnName = $state('');
  let columnWip = $state('');
  let columnError = $state<string | null>(null);
  let savingColumn = $state(false);
  let columnNameInput = $state<HTMLInputElement>();
  let addColumnButton = $state<HTMLButtonElement>();

  function startAddColumn() {
    if (quickCreateColumnId) onCancelQuickCreate();
    addingColumn = true;
    columnName = '';
    columnWip = '';
    columnError = null;
    void tick().then(() => columnNameInput?.focus());
  }

  function cancelAddColumn() {
    addingColumn = false;
    columnError = null;
    void tick().then(() => addColumnButton?.focus());
  }

  async function submitAddColumn(event: SubmitEvent) {
    event.preventDefault();
    if (savingColumn) return;

    const name = columnName.trim();
    if (!name) {
      columnError = 'Informe um nome para a coluna.';
      columnNameInput?.focus();
      return;
    }

    let wipLimit: number | null = null;
    const rawWip = columnWip.trim();
    if (rawWip !== '') {
      if (!/^\d+$/.test(rawWip) || Number(rawWip) < 1 || Number(rawWip) > 999) {
        columnError = 'O limite de WIP deve ser um número inteiro entre 1 e 999.';
        return;
      }
      wipLimit = Number(rawWip);
    }

    savingColumn = true;
    columnError = null;
    const ok = await onCreateColumn(name, wipLimit);
    savingColumn = false;
    if (ok) {
      addingColumn = false;
      void tick().then(() => addColumnButton?.focus());
    } else {
      columnError = 'Não foi possível criar a coluna. Tente novamente.';
    }
  }

  function handleAddColumnKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      cancelAddColumn();
    }
  }
</script>

<div class="board-view">
  <div
    class="board-columns"
    data-testid="board-columns"
    role="region"
    aria-label={`Colunas do board ${board.name}`}
  >
    {#each board.columns as column, index (column.id)}
      <div class="column-slot">
        <Column
          {column}
          columnIndex={index}
          columnCount={board.columns.length}
          {focused}
          quickCreateOpen={quickCreateColumnId === column.id}
          {draggingCardId}
          {onFocusCard}
          {onOpenCard}
          {onOpenQuickCreate}
          {onCancelQuickCreate}
          {onSubmitQuickCreate}
          {onMoveCardBy}
          {onDragStartCard}
          {onDragEndCard}
          {onDropCard}
          {onUpdateColumn}
          {onDeleteColumn}
        />
      </div>
    {/each}

    {#if board.columns.length === 0}
      <div class="empty-board">
        <p>Este board ainda não tem colunas.</p>
        <p class="muted">Crie a primeira coluna para começar (ex.: Backlog).</p>
      </div>
    {/if}
  </div>

  <div class="board-footer">
    <div class="add-column">
      {#if addingColumn}
        <form class="add-column-form panel" onsubmit={submitAddColumn} data-testid="add-column-form">
          <label class="field">
            <span>Nome da coluna</span>
            <input
              bind:this={columnNameInput}
              bind:value={columnName}
              maxlength="120"
              placeholder="Ex.: Revisão"
              required
              onkeydown={handleAddColumnKeydown}
            />
          </label>
          <label class="field">
            <span>Limite de WIP <small>(opcional)</small></span>
            <input
              bind:value={columnWip}
              inputmode="numeric"
              placeholder="Ex.: 3"
              onkeydown={handleAddColumnKeydown}
            />
          </label>
          {#if columnError}<p class="form-error" role="alert">{columnError}</p>{/if}
          <div class="add-column-actions">
            <button
              type="submit"
              class="button button--primary button--small"
              disabled={savingColumn}
              data-testid="add-column-submit"
            >
              {savingColumn ? 'Criando…' : 'Adicionar coluna'}
            </button>
            <button type="button" class="button button--ghost button--small" onclick={cancelAddColumn}>
              Cancelar
            </button>
          </div>
        </form>
      {:else}
        <button
          type="button"
          class="add-column-button"
          bind:this={addColumnButton}
          onclick={startAddColumn}
          data-testid="add-column-button"
        >
          + Nova coluna
        </button>
      {/if}
    </div>

    <ShortcutCheatsheet {onStartTutorial} />
  </div>
</div>
