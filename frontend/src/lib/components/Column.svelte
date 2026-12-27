<script lang="ts">
  import { tick } from 'svelte';

  import type { ColumnDetail, UpdateColumnPayload } from '../api/types';
  import type { FocusTarget } from '../keyboard/shortcuts';
  import CardItem from './CardItem.svelte';

  interface Props {
    column: ColumnDetail;
    columnIndex: number;
    columnCount: number;
    focused: FocusTarget | null;
    quickCreateOpen: boolean;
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
    onUpdateColumn: (columnId: string, patch: UpdateColumnPayload) => Promise<boolean>;
    onDeleteColumn: (columnId: string) => Promise<boolean>;
  }

  let {
    column,
    columnIndex,
    columnCount,
    focused,
    quickCreateOpen,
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
    onUpdateColumn,
    onDeleteColumn,
  }: Props = $props();

  // ---- inline column editor -------------------------------------------------
  let editing = $state(false);
  let editName = $state('');
  let editWip = $state('');
  let editError = $state<string | null>(null);
  let saving = $state(false);
  let confirmingDelete = $state(false);
  let deleting = $state(false);
  let editNameInput = $state<HTMLInputElement>();
  let columnElement = $state<HTMLElement>();

  // ---- inline quick-create --------------------------------------------------
  let quickTitle = $state('');
  let quickError = $state<string | null>(null);
  let submittingQuick = $state(false);
  let quickInput = $state<HTMLInputElement>();
  let dragOver = $state(false);

  let cardCount = $derived(column.cards.length);
  let wipExceeded = $derived(column.wip_limit !== null && cardCount > column.wip_limit);
  let headerFocused = $derived(focused?.columnId === column.id && focused.cardId === null);

  // Reset and focus the quick-create input whenever it opens.
  $effect(() => {
    if (!quickCreateOpen) return;
    quickTitle = '';
    quickError = null;
    void tick().then(() => quickInput?.focus());
  });

  function parseWipLimit(raw: string): { value: number | null; error?: string } {
    const trimmed = raw.trim();
    if (trimmed === '') return { value: null };
    if (!/^\d+$/.test(trimmed)) {
      return { value: null, error: 'O limite de WIP deve ser um número inteiro entre 1 e 999.' };
    }
    const value = Number(trimmed);
    if (value < 1 || value > 999) {
      return { value: null, error: 'O limite de WIP deve ser um número inteiro entre 1 e 999.' };
    }
    return { value };
  }

  async function submitQuickCreate(event: SubmitEvent) {
    event.preventDefault();
    if (submittingQuick) return;
    const title = quickTitle.trim();
    if (!title) {
      quickError = 'Digite um título para o card.';
      quickInput?.focus();
      return;
    }
    submittingQuick = true;
    quickError = null;
    const ok = await onSubmitQuickCreate(column.id, title);
    submittingQuick = false;
    if (!ok) {
      quickError = 'Não foi possível criar o card. Tente novamente.';
      quickInput?.focus();
    }
  }

  function startEdit() {
    if (quickCreateOpen) onCancelQuickCreate();
    editing = true;
    confirmingDelete = false;
    editError = null;
    editName = column.name;
    editWip = column.wip_limit === null ? '' : String(column.wip_limit);
    void tick().then(() => {
      editNameInput?.focus();
      editNameInput?.select();
    });
  }

  function cancelEdit() {
    editing = false;
    confirmingDelete = false;
    editError = null;
    void tick().then(() => columnElement?.focus());
  }

  async function submitEdit(event: SubmitEvent) {
    event.preventDefault();
    if (saving) return;
    const name = editName.trim();
    if (!name) {
      editError = 'O nome da coluna não pode ficar vazio.';
      editNameInput?.focus();
      return;
    }
    const wip = parseWipLimit(editWip);
    if (wip.error) {
      editError = wip.error;
      return;
    }
    saving = true;
    editError = null;
    const ok = await onUpdateColumn(column.id, { name, wip_limit: wip.value });
    saving = false;
    if (ok) {
      editing = false;
      void tick().then(() => columnElement?.focus());
    } else {
      editError = 'Não foi possível salvar a coluna. Tente novamente.';
    }
  }

  async function confirmDelete() {
    if (deleting) return;
    deleting = true;
    editError = null;
    const ok = await onDeleteColumn(column.id);
    deleting = false;
    if (!ok) {
      editError = 'Não foi possível excluir a coluna. Tente novamente.';
      confirmingDelete = false;
    }
  }

  function handleEditorKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      event.stopPropagation();
      cancelEdit();
    }
  }

  // ---- drag and drop (mouse) ------------------------------------------------
  function handleCardDragOver(event: DragEvent) {
    if (!draggingCardId) return;
    event.preventDefault();
    event.stopPropagation();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    dragOver = true;
  }

  function handleCardDrop(event: DragEvent, index: number) {
    if (!draggingCardId) return;
    event.preventDefault();
    event.stopPropagation();
    dragOver = false;
    const target = event.currentTarget as HTMLElement | null;
    let rawIndex = index;
    if (target) {
      const rect = target.getBoundingClientRect();
      // Dropping on the lower half inserts after the card, upper half before it.
      if (event.clientY > rect.top + rect.height / 2) rawIndex = index + 1;
    }
    onDropCard(draggingCardId, column.id, rawIndex);
  }

  function handleColumnDragOver(event: DragEvent) {
    if (!draggingCardId) return;
    event.preventDefault();
    if (event.dataTransfer) event.dataTransfer.dropEffect = 'move';
    dragOver = true;
  }

  function handleColumnDragLeave(event: DragEvent) {
    const current = event.currentTarget as HTMLElement | null;
    const next = event.relatedTarget as Node | null;
    if (current && next && current.contains(next)) return;
    dragOver = false;
  }

  function handleColumnDrop(event: DragEvent) {
    if (!draggingCardId) return;
    event.preventDefault();
    dragOver = false;
    // Dropping on the column background appends the card at the end.
    onDropCard(draggingCardId, column.id, column.cards.length);
  }
</script>

<section
  class={{ column: true, 'wip-exceeded': wipExceeded, 'drag-over': dragOver }}
  bind:this={columnElement}
  tabindex="-1"
  data-testid="column"
  data-column-id={column.id}
  data-column-name={column.name}
  data-focused={headerFocused ? 'true' : 'false'}
  data-wip-exceeded={wipExceeded ? 'true' : 'false'}
  aria-label={`Coluna ${column.name}`}
  ondragover={handleColumnDragOver}
  ondragleave={handleColumnDragLeave}
  ondrop={handleColumnDrop}
>
  <header class="column-header">
    <div class="column-heading">
      <h2 class="column-title">{column.name}</h2>
      <span class="count-pill" data-testid="column-count" aria-label={`${cardCount} cards`}>
        {cardCount}
      </span>
      {#if column.wip_limit !== null}
        <span
          class={{ 'wip-badge': true, 'wip-badge--exceeded': wipExceeded }}
          data-testid="wip-badge"
          title="Limite de WIP"
          role="status"
          aria-label={wipExceeded
            ? `Limite de WIP excedido: ${cardCount} de ${column.wip_limit}`
            : `Limite de WIP: ${cardCount} de ${column.wip_limit}`}
        >
          {#if wipExceeded}<span aria-hidden="true">⚠</span>{/if}
          {cardCount}/{column.wip_limit}
          {#if wipExceeded}<span class="wip-warning-text">limite excedido</span>{/if}
        </span>
      {/if}
    </div>
    <button
      type="button"
      class="icon-button"
      aria-label={editing ? `Cancelar edição da coluna ${column.name}` : `Editar coluna ${column.name}`}
      aria-expanded={editing}
      title="Editar coluna"
      onclick={editing ? cancelEdit : startEdit}
      data-testid="edit-column"
    >
      ✎
    </button>
  </header>

  {#if editing}
    <form class="column-editor" onsubmit={submitEdit} data-testid="column-editor">
      <label class="field">
        <span>Nome</span>
        <input
          bind:this={editNameInput}
          bind:value={editName}
          maxlength="120"
          required
          onkeydown={handleEditorKeydown}
        />
      </label>
      <label class="field">
        <span>Limite de WIP <small>(vazio = sem limite)</small></span>
        <input
          bind:value={editWip}
          inputmode="numeric"
          placeholder="Ex.: 3"
          data-testid="column-editor-wip"
          onkeydown={handleEditorKeydown}
        />
      </label>
      {#if editError}<p class="form-error" role="alert">{editError}</p>{/if}
      <div class="column-editor-actions">
        <button type="submit" class="button button--primary button--small" disabled={saving}>
          {saving ? 'Salvando…' : 'Salvar'}
        </button>
        <button type="button" class="button button--ghost button--small" onclick={cancelEdit}>
          Cancelar
        </button>
        {#if confirmingDelete}
          <button
            type="button"
            class="button button--danger button--small"
            onclick={confirmDelete}
            disabled={deleting}
            data-testid="column-confirm-delete"
          >
            {deleting ? 'Excluindo…' : 'Confirmar exclusão'}
          </button>
        {:else}
          <button
            type="button"
            class="button button--danger-ghost button--small"
            onclick={() => (confirmingDelete = true)}
          >
            Excluir coluna
          </button>
        {/if}
      </div>
    </form>
  {/if}

  <div class="column-cards" data-testid="column-cards">
    {#each column.cards as card, index (card.id)}
      <div
        class="card-slot"
        role="group"
        aria-label={`Posição de ${card.code} (arraste para reordenar)`}
        ondragover={(event) => handleCardDragOver(event)}
        ondrop={(event) => handleCardDrop(event, index)}
      >
        <CardItem
          {card}
          isFocused={focused?.cardId === card.id}
          canMoveLeft={columnIndex > 0}
          canMoveRight={columnIndex < columnCount - 1}
          dragging={draggingCardId === card.id}
          onFocus={onFocusCard}
          onOpen={onOpenCard}
          onMoveBy={onMoveCardBy}
          onDragStart={onDragStartCard}
          onDragEnd={onDragEndCard}
        />
      </div>
    {/each}
    {#if cardCount === 0 && !quickCreateOpen}
      <p class="column-empty">Sem cards. Pressione <kbd>c</kbd> ou use “Adicionar card”.</p>
    {/if}
  </div>

  {#if quickCreateOpen}
    <form class="quick-create" onsubmit={submitQuickCreate} data-testid="quick-create">
      <label class="sr-only" for={`quick-create-${column.id}`}>
        Título do novo card em {column.name}
      </label>
      <input
        bind:this={quickInput}
        id={`quick-create-${column.id}`}
        bind:value={quickTitle}
        type="text"
        placeholder="Título do card…"
        maxlength="200"
        autocomplete="off"
        data-testid="quick-create-input"
        aria-invalid={quickError ? 'true' : undefined}
      />
      <div class="quick-create-actions">
        <button
          type="submit"
          class="button button--primary button--small"
          disabled={submittingQuick}
          data-testid="quick-create-submit"
        >
          {submittingQuick ? 'Criando…' : 'Adicionar'}
        </button>
        <button
          type="button"
          class="button button--ghost button--small"
          onclick={onCancelQuickCreate}
        >
          Cancelar
        </button>
      </div>
      {#if quickError}<p class="form-error" role="alert">{quickError}</p>{/if}
    </form>
  {:else}
    <button
      type="button"
      class="add-card-button"
      onclick={() => onOpenQuickCreate(column.id)}
      data-testid="add-card-button"
    >
      + Adicionar card
    </button>
  {/if}
</section>
