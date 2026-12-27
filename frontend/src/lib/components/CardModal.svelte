<script lang="ts">
  import { onMount, untrack } from 'svelte';

  import {
    PRIORITIES,
    PRIORITY_LABELS,
    type Card,
    type ColumnDetail,
    type Priority,
    type UpdateCardPayload,
  } from '../api/types';
  import { trapTabKey } from '../keyboard/shortcuts';

  interface Props {
    card: Card;
    columns: ColumnDetail[];
    onClose: () => void;
    onSave: (cardId: string, payload: UpdateCardPayload) => Promise<boolean>;
    onMove: (cardId: string, targetColumnId: string) => Promise<boolean>;
    onDelete: (cardId: string) => Promise<boolean>;
  }

  let { card, columns, onClose, onSave, onMove, onDelete }: Props = $props();

  // The modal is keyed by card id in App.svelte, so capturing the initial
  // values once per opened card is intentional (the column selector below
  // stays in sync with `card.column_id` through the prop).
  let title = $state(untrack(() => card.title));
  let description = $state(untrack(() => card.description));
  let priority = $state<Priority>(untrack(() => card.priority));
  let formError = $state<string | null>(null);
  let saving = $state(false);
  let moving = $state(false);
  let confirmingDelete = $state(false);
  let deleting = $state(false);
  let dialogElement = $state<HTMLDivElement>();
  let titleInput = $state<HTMLInputElement>();

  onMount(() => {
    titleInput?.focus();
    titleInput?.select();
  });

  async function handleSubmit(event: SubmitEvent) {
    event.preventDefault();
    if (saving) return;

    const trimmed = title.trim();
    if (!trimmed) {
      formError = 'O título não pode ficar vazio.';
      titleInput?.focus();
      return;
    }

    saving = true;
    formError = null;
    const ok = await onSave(card.id, {
      title: trimmed,
      description: description.trim(),
      priority,
    });
    saving = false;

    if (ok) {
      onClose();
    } else {
      formError = 'Não foi possível salvar o card. Tente novamente.';
    }
  }

  async function handleMoveSelect(event: Event) {
    const select = event.currentTarget as HTMLSelectElement;
    const targetColumnId = select.value;

    if (targetColumnId === card.column_id || moving) {
      select.value = card.column_id;
      return;
    }

    moving = true;
    formError = null;
    const ok = await onMove(card.id, targetColumnId);
    moving = false;

    if (!ok) {
      select.value = card.column_id;
      formError = 'Não foi possível mover o card. Tente novamente.';
    }
  }

  async function handleDelete() {
    if (deleting) return;
    deleting = true;
    formError = null;
    const ok = await onDelete(card.id);
    deleting = false;
    if (!ok) {
      confirmingDelete = false;
      formError = 'Não foi possível excluir o card. Tente novamente.';
    }
  }

  function handleDialogKeydown(event: KeyboardEvent) {
    if (event.key === 'Enter' && (event.ctrlKey || event.metaKey)) {
      event.preventDefault();
      dialogElement?.querySelector('form')?.requestSubmit();
      return;
    }
    trapTabKey(dialogElement, event);
  }
</script>

<div class="modal-layer">
  <button
    type="button"
    class="modal-backdrop"
    aria-label="Fechar modal"
    tabindex="-1"
    onclick={onClose}
  ></button>

  <div
    class="modal"
    role="dialog"
    aria-modal="true"
    aria-labelledby="card-modal-heading"
    tabindex="-1"
    bind:this={dialogElement}
    onkeydown={handleDialogKeydown}
    data-testid="card-modal"
  >
    <header class="modal-header">
      <div class="modal-heading">
        <span class="card-code" data-testid="card-modal-code">{card.code}</span>
        <h2 id="card-modal-heading">Editar card</h2>
      </div>
      <button
        type="button"
        class="icon-button"
        aria-label="Fechar modal"
        onclick={onClose}
        data-testid="card-modal-close-icon"
      >
        ✕
      </button>
    </header>

    <form class="modal-body" onsubmit={handleSubmit}>
      <label class="field">
        <span>Título</span>
        <input
          bind:this={titleInput}
          bind:value={title}
          maxlength="200"
          required
          data-testid="card-modal-title"
        />
      </label>

      <label class="field">
        <span>Descrição</span>
        <textarea
          bind:value={description}
          rows="5"
          maxlength="10000"
          placeholder="Detalhes, critérios de aceite, links…"
          data-testid="card-modal-description"
        ></textarea>
      </label>

      <div class="field-row">
        <label class="field">
          <span>Prioridade</span>
          <select bind:value={priority} data-testid="card-modal-priority">
            {#each PRIORITIES as option (option)}
              <option value={option}>{PRIORITY_LABELS[option]}</option>
            {/each}
          </select>
        </label>

        <label class="field">
          <span>Coluna</span>
          <select
            value={card.column_id}
            onchange={handleMoveSelect}
            disabled={moving}
            data-testid="card-modal-column"
          >
            {#each columns as column (column.id)}
              <option value={column.id}>{column.name}</option>
            {/each}
          </select>
        </label>
      </div>

      {#if formError}
        <p class="form-error" role="alert" data-testid="card-modal-error">{formError}</p>
      {/if}

      <footer class="modal-actions">
        {#if confirmingDelete}
          <span class="confirm-delete">
            <button
              type="button"
              class="button button--danger button--small"
              onclick={handleDelete}
              disabled={deleting}
              data-testid="card-modal-confirm-delete"
            >
              {deleting ? 'Excluindo…' : 'Confirmar exclusão'}
            </button>
            <button
              type="button"
              class="button button--ghost button--small"
              onclick={() => (confirmingDelete = false)}
            >
              Cancelar
            </button>
          </span>
        {:else}
          <button
            type="button"
            class="button button--danger-ghost button--small"
            onclick={() => (confirmingDelete = true)}
            data-testid="card-modal-delete"
          >
            Excluir
          </button>
        {/if}
        <span class="spacer"></span>
        <button
          type="button"
          class="button button--ghost"
          onclick={onClose}
          data-testid="card-modal-close"
        >
          Fechar
        </button>
        <button
          type="submit"
          class="button button--primary"
          disabled={saving}
          data-testid="card-modal-save"
        >
          {saving ? 'Salvando…' : 'Salvar'}
        </button>
      </footer>
    </form>
  </div>
</div>
