<script lang="ts">
  import { PRIORITY_LABELS, type Card } from '../api/types';

  interface Props {
    card: Card;
    isFocused: boolean;
    canMoveLeft: boolean;
    canMoveRight: boolean;
    dragging: boolean;
    onFocus: (columnId: string, cardId: string) => void;
    onOpen: (cardId: string) => void;
    onMoveBy: (cardId: string, direction: -1 | 1) => void;
    onDragStart: (cardId: string) => void;
    onDragEnd: () => void;
  }

  let {
    card,
    isFocused,
    canMoveLeft,
    canMoveRight,
    dragging,
    onFocus,
    onOpen,
    onMoveBy,
    onDragStart,
    onDragEnd,
  }: Props = $props();

  function handleDragStart(event: DragEvent) {
    if (event.dataTransfer) {
      event.dataTransfer.effectAllowed = 'move';
      event.dataTransfer.setData('text/plain', card.id);
    }
    onDragStart(card.id);
  }

  function handleDragEnd() {
    onDragEnd();
  }
</script>

<article
  class={{ card: true, dragging }}
  data-testid="card"
  data-card-id={card.id}
  data-card-code={card.code}
  data-card-title={card.title}
  data-card-priority={card.priority}
  data-column-id={card.column_id}
  data-focused={isFocused ? 'true' : 'false'}
  draggable="true"
  aria-label={`Card ${card.code}: ${card.title}`}
  ondragstart={handleDragStart}
  ondragend={handleDragEnd}
>
  <button
    type="button"
    class="card-main"
    tabindex={isFocused ? 0 : -1}
    onclick={() => onOpen(card.id)}
    onfocus={() => onFocus(card.column_id, card.id)}
  >
    <span class="card-topline">
      <span class="card-code">{card.code}</span>
      <span class="priority-badge" data-priority={card.priority}>{PRIORITY_LABELS[card.priority]}</span>
    </span>
    <span class="card-title">{card.title}</span>
    {#if card.description}
      <span class="card-description">{card.description}</span>
    {/if}
  </button>

  <div class="card-actions">
    <button
      type="button"
      class="icon-button card-move"
      aria-label={`Mover ${card.code} para a coluna anterior`}
      title="Mover para a coluna anterior"
      disabled={!canMoveLeft}
      onclick={() => onMoveBy(card.id, -1)}
      data-testid="card-move-prev"
    >
      ←
    </button>
    <button
      type="button"
      class="icon-button card-move"
      aria-label={`Mover ${card.code} para a próxima coluna`}
      title="Mover para a próxima coluna"
      disabled={!canMoveRight}
      onclick={() => onMoveBy(card.id, 1)}
      data-testid="card-move-next"
    >
      →
    </button>
  </div>
</article>
