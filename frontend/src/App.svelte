<script lang="ts">
  import { onMount } from 'svelte';

  import { api, ApiError } from './lib/api/client';
  import type {
    Board,
    BoardDetail,
    Card,
    ColumnDetail,
    CreateBoardPayload,
    UpdateCardPayload,
    UpdateColumnPayload,
  } from './lib/api/types';
  import {
    isEditableTarget,
    resolveShortcut,
    rowAfterVerticalMove,
    targetRowForColumn,
    type FocusTarget,
    type ShortcutAction,
  } from './lib/keyboard/shortcuts';
  import BoardView from './lib/components/BoardView.svelte';
  import CardModal from './lib/components/CardModal.svelte';
  import CommandPalette from './lib/components/CommandPalette.svelte';
  import ShortcutHelpModal from './lib/components/ShortcutHelpModal.svelte';
  import TutorialOverlay from './lib/components/TutorialOverlay.svelte';

  type Theme = 'dark' | 'light';
  type ToastKind = 'info' | 'error' | 'success';
  type Route = { view: 'home' } | { view: 'board'; boardId: string };

  const BOARD_HASH_PREFIX = '#/board/';
  const THEME_STORAGE_KEY = 'kb-theme';
  const TUTORIAL_STORAGE_KEY = 'kb-tutorial-v1';
  const dateFormatter = new Intl.DateTimeFormat('pt-BR', { dateStyle: 'short', timeStyle: 'short' });

  // ---- routing & server data ------------------------------------------------
  let route = $state<Route>(parseRoute(window.location.hash));
  let boards = $state<Board[]>([]);
  let currentBoard = $state<BoardDetail | null>(null);
  let loading = $state(true);
  let loadError = $state<string | null>(null);

  // ---- keyboard focus & layers ----------------------------------------------
  let focused = $state<FocusTarget | null>(null);
  let quickCreateColumnId = $state<string | null>(null);
  let editingCardId = $state<string | null>(null);
  let paletteOpen = $state(false);
  let helpOpen = $state(false);
  let tutorialOpen = $state(false);
  let draggingCardId = $state<string | null>(null);

  let layerOpen = $derived(
    paletteOpen ||
      helpOpen ||
      tutorialOpen ||
      editingCardId !== null ||
      quickCreateColumnId !== null,
  );

  let editingCard = $derived.by(() => {
    if (!editingCardId || !currentBoard) return null;
    for (const column of currentBoard.columns) {
      const found = column.cards.find((card) => card.id === editingCardId);
      if (found) return found;
    }
    return null;
  });

  let focusedColumnName = $derived(
    focused && currentBoard
      ? (currentBoard.columns.find((column) => column.id === focused?.columnId)?.name ?? '')
      : '',
  );

  // ---- ui feedback ------------------------------------------------------------
  let toast = $state<{ kind: ToastKind; message: string } | null>(null);
  let toastTimer: ReturnType<typeof setTimeout> | undefined;
  let theme = $state<Theme>('dark');

  // ---- home (board list + create board) ---------------------------------------
  let newBoardName = $state('');
  let newBoardPrefix = $state('');
  let newBoardDefaultColumns = $state(true);
  let creatingBoard = $state(false);
  let boardFormError = $state<string | null>(null);

  // ============================================================================
  // Routing
  // ============================================================================
  function parseRoute(hash: string): Route {
    if (hash.startsWith(BOARD_HASH_PREFIX)) {
      const boardId = decodeURIComponent(hash.slice(BOARD_HASH_PREFIX.length));
      if (boardId) return { view: 'board', boardId };
    }
    return { view: 'home' };
  }

  function navigateToBoard(boardId: string) {
    const hash = `${BOARD_HASH_PREFIX}${encodeURIComponent(boardId)}`;
    if (window.location.hash === hash) {
      route = { view: 'board', boardId };
      void activateRoute();
    } else {
      window.location.hash = hash;
    }
  }

  function navigateHome() {
    if (window.location.hash === '' || window.location.hash === '#/') {
      route = { view: 'home' };
      void activateRoute();
    } else {
      window.location.hash = '#/';
    }
  }

  function onHashChange() {
    route = parseRoute(window.location.hash);
    void activateRoute();
  }

  async function activateRoute() {
    resetLayers();
    focused = null;
    if (route.view === 'board') {
      await loadBoard(route.boardId);
    } else {
      currentBoard = null;
      await loadBoards();
    }
  }

  async function loadBoards() {
    loading = true;
    loadError = null;
    try {
      boards = await api.listBoards();
    } catch {
      loadError = 'Não foi possível carregar os boards. Verifique se o backend está rodando em http://127.0.0.1:3100.';
    } finally {
      loading = false;
    }
  }

  async function loadBoard(boardId: string) {
    loading = true;
    loadError = null;
    currentBoard = null;
    try {
      const detail = await api.getBoard(boardId);
      sortByPosition(detail.columns);
      for (const column of detail.columns) sortByPosition(column.cards);
      currentBoard = detail;
      focused = initialFocus(detail);
      // First visit to any board: walk the user through the keyboard basics.
      if (!hasSeenTutorial()) startTutorial();
    } catch (error) {
      loadError =
        error instanceof ApiError && error.status === 404
          ? 'Board não encontrado. Ele pode ter sido removido.'
          : 'Não foi possível carregar o board. Verifique se o backend está rodando.';
    } finally {
      loading = false;
    }
  }

  function initialFocus(board: BoardDetail): FocusTarget | null {
    const firstColumn = board.columns[0];
    if (!firstColumn) return null;
    const firstCard = firstColumn.cards[0];
    return { columnId: firstColumn.id, cardId: firstCard ? firstCard.id : null };
  }

  function resetLayers() {
    if (tutorialOpen) {
      tutorialOpen = false;
      markTutorialSeen();
    }
    quickCreateColumnId = null;
    editingCardId = null;
    paletteOpen = false;
    helpOpen = false;
    draggingCardId = null;
  }

  function hasSeenTutorial(): boolean {
    try {
      return localStorage.getItem(TUTORIAL_STORAGE_KEY) === 'done';
    } catch {
      // Without storage we cannot remember the choice: never auto-open.
      return true;
    }
  }

  function markTutorialSeen() {
    try {
      localStorage.setItem(TUTORIAL_STORAGE_KEY, 'done');
    } catch {
      // Ignore storage failures.
    }
  }

  // ============================================================================
  // Lifecycle, theme and toasts
  // ============================================================================
  onMount(() => {
    try {
      const stored = localStorage.getItem(THEME_STORAGE_KEY);
      if (stored === 'light' || stored === 'dark') theme = stored;
    } catch {
      // Storage can be unavailable (private mode); keep the default theme.
    }
    void activateRoute();
  });

  $effect(() => {
    document.documentElement.dataset.theme = theme;
    try {
      localStorage.setItem(THEME_STORAGE_KEY, theme);
    } catch {
      // Ignore storage failures.
    }
  });

  $effect(() => {
    document.body.classList.toggle('modal-open', layerOpen);
    return () => document.body.classList.remove('modal-open');
  });

  function toggleTheme() {
    theme = theme === 'dark' ? 'light' : 'dark';
  }

  function showToast(kind: ToastKind, message: string) {
    toast = { kind, message };
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => {
      toast = null;
    }, 4000);
  }

  function formatDate(iso: string): string {
    const date = new Date(iso);
    return Number.isNaN(date.getTime()) ? iso : dateFormatter.format(date);
  }

  // ============================================================================
  // Focus engine
  // ============================================================================
  function sortByPosition<T extends { position: number; id: string }>(items: T[]): T[] {
    return items.sort((a, b) => a.position - b.position || a.id.localeCompare(b.id));
  }

  function findColumn(cardId: string): { column: ColumnDetail; index: number; card: Card } | null {
    if (!currentBoard) return null;
    for (const column of currentBoard.columns) {
      const index = column.cards.findIndex((card) => card.id === cardId);
      if (index >= 0) {
        const card = column.cards[index];
        if (card) return { column, index, card };
      }
    }
    return null;
  }

  function setFocused(columnId: string, cardId: string | null) {
    if (focused && focused.columnId === columnId && focused.cardId === cardId) return;
    focused = { columnId, cardId };
  }

  function escapeSelectorValue(value: string): string {
    return value.replace(/["\\]/g, '\\$&');
  }

  function focusDom(target: FocusTarget) {
    const selector = target.cardId
      ? `[data-testid="card"][data-card-id="${escapeSelectorValue(target.cardId)}"] .card-main`
      : `[data-testid="column"][data-column-id="${escapeSelectorValue(target.columnId)}"]`;
    const element = document.querySelector<HTMLElement>(selector);
    if (!element) return;
    element.focus({ preventScroll: true });
    element.scrollIntoView({ block: 'nearest', inline: 'nearest' });
  }

  // Whenever the keyboard focus changes and no layer owns the keyboard, put
  // the DOM focus on the matching card (or column) and keep it visible. When
  // a layer closes, this is also what restores focus to the active card.
  $effect(() => {
    const target = focused;
    const blocked = layerOpen;
    const ready = currentBoard !== null;
    if (!target || blocked || !ready) return;
    focusDom(target);
  });

  function moveFocusHorizontal(delta: -1 | 1) {
    const active = focused;
    if (!currentBoard || !active) return;
    const columns = currentBoard.columns;
    const fromIndex = columns.findIndex((column) => column.id === active.columnId);
    if (fromIndex < 0) return;

    const toIndex = fromIndex + delta;
    if (toIndex < 0 || toIndex >= columns.length) return;

    const fromColumn = columns[fromIndex];
    const toColumn = columns[toIndex];
    if (!fromColumn || !toColumn) return;

    const currentRow = active.cardId
      ? fromColumn.cards.findIndex((card) => card.id === active.cardId)
      : -1;
    const row = targetRowForColumn(currentRow, toColumn.cards.length);
    const nextCard = row >= 0 ? toColumn.cards[row] : undefined;
    setFocused(toColumn.id, nextCard ? nextCard.id : null);
  }

  function moveFocusVertical(delta: -1 | 1) {
    const active = focused;
    if (!currentBoard || !active) return;
    const column = currentBoard.columns.find((candidate) => candidate.id === active.columnId);
    if (!column || column.cards.length === 0) return;

    const currentRow = active.cardId
      ? column.cards.findIndex((card) => card.id === active.cardId)
      : -1;
    const nextRow = rowAfterVerticalMove(currentRow, delta, column.cards.length);
    const nextCard = nextRow >= 0 ? column.cards[nextRow] : undefined;
    if (!nextCard) return;
    setFocused(column.id, nextCard.id);
  }

  // ============================================================================
  // Global keyboard handling
  // ============================================================================
  function onWindowKeydown(event: KeyboardEvent) {
    if (event.defaultPrevented || event.isComposing) return;

    // Ctrl+K / Cmd+K toggles the palette, including closing it from its input.
    const paletteCombo =
      (event.ctrlKey || event.metaKey) &&
      !event.altKey &&
      !event.shiftKey &&
      event.key.toLowerCase() === 'k';
    if (paletteCombo) {
      if (route.view !== 'board' || !currentBoard) return;
      if (editingCardId !== null || helpOpen || tutorialOpen || quickCreateColumnId !== null) {
        return;
      }
      event.preventDefault();
      togglePalette();
      return;
    }

    const action = resolveShortcut(event, {
      editable: isEditableTarget(event.target),
      layerOpen,
    });
    if (!action) return;

    event.preventDefault();
    void dispatchAction(action, event);
  }

  async function dispatchAction(action: ShortcutAction, event: KeyboardEvent) {
    if (action.type === 'close-layer') {
      closeTopLayer();
      return;
    }
    if (action.type === 'toggle-palette') {
      togglePalette();
      return;
    }
    if (action.type === 'toggle-help') {
      openHelp();
      return;
    }
    if (!currentBoard) return;

    // Holding a key may repeat navigation, but never mutating actions.
    if (event.repeat) return;

    switch (action.type) {
      case 'focus-left':
        moveFocusHorizontal(-1);
        break;
      case 'focus-right':
        moveFocusHorizontal(1);
        break;
      case 'focus-up':
        moveFocusVertical(-1);
        break;
      case 'focus-down':
        moveFocusVertical(1);
        break;
      case 'move-card-left':
      case 'move-card-right': {
        const active = focused;
        if (!active?.cardId) return;
        await moveCardByColumnOffset(active.cardId, action.type === 'move-card-left' ? -1 : 1);
        break;
      }
      case 'move-card-up':
        await reorderFocusedCard(-1);
        break;
      case 'move-card-down':
        await reorderFocusedCard(1);
        break;
      case 'create-card': {
        const active = focused;
        if (!active) return;
        if (quickCreateColumnId === active.columnId) return;
        quickCreateColumnId = active.columnId;
        break;
      }
      case 'open-card': {
        const active = focused;
        if (active?.cardId) openCardModal(active.cardId);
        break;
      }
    }
  }

  function closeTopLayer() {
    if (paletteOpen) paletteOpen = false;
    else if (helpOpen) helpOpen = false;
    else if (tutorialOpen) closeTutorial();
    else if (editingCardId !== null) editingCardId = null;
    else if (quickCreateColumnId !== null) quickCreateColumnId = null;
  }

  // ============================================================================
  // Layers: palette, help, card modal, inline quick-create
  // ============================================================================
  function togglePalette() {
    if (route.view !== 'board' || !currentBoard) return;
    if (paletteOpen) {
      paletteOpen = false;
      return;
    }
    if (editingCardId !== null || helpOpen || tutorialOpen) return;
    quickCreateColumnId = null;
    paletteOpen = true;
  }

  function openHelp() {
    if (route.view !== 'board' || !currentBoard) return;
    quickCreateColumnId = null;
    editingCardId = null;
    paletteOpen = false;
    tutorialOpen = false;
    helpOpen = true;
  }

  function closeHelp() {
    helpOpen = false;
  }

  function startTutorial() {
    if (!currentBoard) return;
    quickCreateColumnId = null;
    editingCardId = null;
    paletteOpen = false;
    helpOpen = false;
    tutorialOpen = true;
  }

  function closeTutorial() {
    tutorialOpen = false;
    markTutorialSeen();
  }

  function openTutorialFromPalette() {
    paletteOpen = false;
    startTutorial();
  }

  function openTutorialFromHelp() {
    helpOpen = false;
    startTutorial();
  }

  function openCardModal(cardId: string) {
    if (!currentBoard) return;
    const located = findColumn(cardId);
    if (!located) return;
    quickCreateColumnId = null;
    paletteOpen = false;
    helpOpen = false;
    focused = { columnId: located.column.id, cardId };
    editingCardId = cardId;
  }

  function closeCardModal() {
    editingCardId = null;
  }

  function handleFocusCard(columnId: string, cardId: string) {
    if (quickCreateColumnId !== null) quickCreateColumnId = null;
    setFocused(columnId, cardId);
  }

  function selectPaletteCard(card: Card) {
    if (!currentBoard) return;
    const located = findColumn(card.id);
    paletteOpen = false;
    if (located) focused = { columnId: located.column.id, cardId: card.id };
  }

  function createFromPalette() {
    if (!currentBoard) return;
    const columnId = focused?.columnId ?? currentBoard.columns[0]?.id;
    paletteOpen = false;
    if (!columnId) return;
    if (!focused || focused.columnId !== columnId) focused = { columnId, cardId: null };
    quickCreateColumnId = columnId;
  }

  function openHelpFromPalette() {
    paletteOpen = false;
    helpOpen = true;
  }

  function handleOpenQuickCreate(columnId: string) {
    if (!currentBoard) return;
    if (focused?.columnId !== columnId) focused = { columnId, cardId: null };
    editingCardId = null;
    paletteOpen = false;
    helpOpen = false;
    quickCreateColumnId = columnId;
  }

  function cancelQuickCreate() {
    quickCreateColumnId = null;
  }

  // ============================================================================
  // Board mutations
  // ============================================================================
  async function submitCreateBoard(event: SubmitEvent) {
    event.preventDefault();
    if (creatingBoard) return;

    const name = newBoardName.trim();
    if (!name) {
      boardFormError = 'Informe um nome para o board.';
      return;
    }
    const prefix = newBoardPrefix.trim();
    if (prefix && !/^[A-Za-z0-9]{2,6}$/.test(prefix)) {
      boardFormError = 'O prefixo deve ter de 2 a 6 letras ou números.';
      return;
    }

    creatingBoard = true;
    boardFormError = null;
    const payload: CreateBoardPayload = { name, with_default_columns: newBoardDefaultColumns };
    if (prefix) payload.key_prefix = prefix;

    try {
      const board = await api.createBoard(payload);
      newBoardName = '';
      newBoardPrefix = '';
      newBoardDefaultColumns = true;
      navigateToBoard(board.id);
    } catch (error) {
      boardFormError =
        error instanceof ApiError && error.status === 400
          ? 'Dados inválidos. Verifique o nome e o prefixo.'
          : 'Não foi possível criar o board. Tente novamente.';
    } finally {
      creatingBoard = false;
    }
  }

  async function submitQuickCreate(columnId: string, rawTitle: string): Promise<boolean> {
    if (!currentBoard) return false;
    const title = rawTitle.trim();
    if (!title) return false;

    try {
      const card = await api.createCard(columnId, { title });
      const column = currentBoard.columns.find((candidate) => candidate.id === columnId);
      if (!column) return false;
      column.cards.push(card);
      sortByPosition(column.cards);
      currentBoard.updated_at = card.updated_at;
      quickCreateColumnId = null;
      focused = { columnId, cardId: card.id };
      showToast('success', `${card.code} criado em ${column.name}.`);
      return true;
    } catch {
      showToast('error', 'Não foi possível criar o card.');
      return false;
    }
  }

  /**
   * Mirrors backend `positioning.rs`: append = last + 1000, prepend = first -
   * 1000, between = midpoint. Returns `null` when no distinct f64 fits in the
   * gap (precision exhausted), so the move can be aborted before mutating.
   */
  function computePosition(sortedRemaining: Card[], index: number): number | null {
    const before = index > 0 ? sortedRemaining[index - 1]?.position : undefined;
    const after = index < sortedRemaining.length ? sortedRemaining[index]?.position : undefined;

    if (before === undefined && after === undefined) return 1000;
    if (before === undefined && after !== undefined) return after - 1000;
    if (after === undefined && before !== undefined) return before + 1000;

    if (before !== undefined && after !== undefined) {
      const middle = before + (after - before) / 2;
      if (!Number.isFinite(middle) || middle <= before || middle >= after) return null;
      return middle;
    }

    return null;
  }

  /**
   * Moves a card to `targetColumnId` inserting it at `rawIndex` (an index in
   * the target column's list *including* the dragged card when it already
   * lives there). Applies the change optimistically, persists it via
   * `POST /api/cards/{id}/move`, and rolls back on failure.
   */
  async function moveCard(
    cardId: string,
    targetColumnId: string,
    rawIndex: number,
  ): Promise<boolean> {
    if (!currentBoard) return false;

    const located = findColumn(cardId);
    const targetColumn = currentBoard.columns.find((candidate) => candidate.id === targetColumnId);
    if (!located || !targetColumn) return false;

    const sourceColumn = located.column;
    const originalColumnId = sourceColumn.id;
    const sameColumn = sourceColumn.id === targetColumn.id;

    const remaining = targetColumn.cards
      .filter((candidate) => candidate.id !== cardId)
      .slice()
      .sort((a, b) => a.position - b.position || a.id.localeCompare(b.id));

    let index = rawIndex;
    if (sameColumn && located.index < rawIndex) index -= 1;
    index = Math.max(0, Math.min(index, remaining.length));

    const position = computePosition(remaining, index);
    if (position === null) {
      showToast('error', 'Não foi possível calcular uma posição entre esses cards.');
      return false;
    }

    // Snapshots for rollback (plain copies of the card fields).
    const sourceSnapshot = sourceColumn.cards.map((candidate) => ({ ...candidate }));
    const targetSnapshot = sameColumn
      ? []
      : targetColumn.cards.map((candidate) => ({ ...candidate }));

    // Optimistic update.
    const card = located.card;
    card.column_id = targetColumn.id;
    card.position = position;
    const updatedTarget = [...remaining];
    updatedTarget.splice(index, 0, card);
    sortByPosition(updatedTarget);
    targetColumn.cards = updatedTarget;
    if (!sameColumn) {
      sourceColumn.cards = sourceColumn.cards.filter((candidate) => candidate.id !== cardId);
    }
    focused = { columnId: targetColumn.id, cardId };

    try {
      const saved = await api.moveCard(cardId, {
        target_column_id: targetColumn.id,
        position,
      });
      const current = findColumn(cardId);
      // Reconcile with the server only if no newer optimistic move replaced
      // this position while the request was in flight.
      if (current && current.card.position === position) {
        current.card.position = saved.position;
        current.card.updated_at = saved.updated_at;
        if (current.column.id === targetColumn.id) sortByPosition(current.column.cards);
      }
      return true;
    } catch {
      sourceColumn.cards = sourceSnapshot;
      sortByPosition(sourceColumn.cards);
      if (!sameColumn) {
        targetColumn.cards = targetSnapshot;
        sortByPosition(targetColumn.cards);
      }
      focused = { columnId: originalColumnId, cardId };
      showToast('error', 'Não foi possível mover o card. A posição anterior foi restaurada.');
      return false;
    }
  }

  async function moveCardByColumnOffset(cardId: string, delta: -1 | 1) {
    if (!currentBoard) return;
    const located = findColumn(cardId);
    if (!located) return;
    const columnIndex = currentBoard.columns.findIndex(
      (candidate) => candidate.id === located.column.id,
    );
    const target = currentBoard.columns[columnIndex + delta];
    if (!target) {
      showToast(
        'info',
        delta < 0 ? 'O card já está na primeira coluna.' : 'O card já está na última coluna.',
      );
      return;
    }
    await moveCard(cardId, target.id, target.cards.length);
  }

  async function reorderFocusedCard(delta: -1 | 1) {
    const active = focused;
    if (!currentBoard || !active?.cardId) return;
    const located = findColumn(active.cardId);
    if (!located) return;

    const targetIndex = located.index + delta;
    if (targetIndex < 0 || targetIndex >= located.column.cards.length) return;

    const rawIndex = delta === 1 ? located.index + 2 : located.index - 1;
    await moveCard(active.cardId, located.column.id, rawIndex);
  }

  function handleDropCard(cardId: string, targetColumnId: string, rawIndex: number) {
    draggingCardId = null;
    void moveCard(cardId, targetColumnId, rawIndex);
  }

  async function saveCard(cardId: string, payload: UpdateCardPayload): Promise<boolean> {
    try {
      const saved = await api.updateCard(cardId, payload);
      const located = findColumn(cardId);
      if (located) {
        located.card.title = saved.title;
        located.card.description = saved.description;
        located.card.priority = saved.priority;
        located.card.updated_at = saved.updated_at;
      }
      showToast('success', `${saved.code} salvo.`);
      return true;
    } catch {
      showToast('error', 'Não foi possível salvar o card.');
      return false;
    }
  }

  async function moveCardFromModal(cardId: string, targetColumnId: string): Promise<boolean> {
    if (!currentBoard) return false;
    const target = currentBoard.columns.find((candidate) => candidate.id === targetColumnId);
    if (!target) return false;
    const moved = await moveCard(cardId, targetColumnId, target.cards.length);
    if (moved) showToast('success', `Card movido para ${target.name}.`);
    return moved;
  }

  async function deleteCard(cardId: string): Promise<boolean> {
    const located = findColumn(cardId);
    if (!located) return false;
    const { column, index, card } = located;

    try {
      await api.deleteCard(cardId);
      column.cards = column.cards.filter((candidate) => candidate.id !== cardId);
      const next = column.cards[Math.min(index, column.cards.length - 1)];
      editingCardId = null;
      focused = { columnId: column.id, cardId: next ? next.id : null };
      showToast('success', `${card.code} excluído.`);
      return true;
    } catch {
      showToast('error', 'Não foi possível excluir o card.');
      return false;
    }
  }

  async function createColumn(rawName: string, wipLimit: number | null): Promise<boolean> {
    if (!currentBoard) return false;
    try {
      const column = await api.createColumn(currentBoard.id, {
        name: rawName,
        ...(wipLimit !== null ? { wip_limit: wipLimit } : {}),
      });
      currentBoard.columns.push({ ...column, cards: [] });
      sortByPosition(currentBoard.columns);
      showToast('success', `Coluna “${column.name}” criada.`);
      return true;
    } catch {
      showToast('error', 'Não foi possível criar a coluna.');
      return false;
    }
  }

  async function updateColumn(columnId: string, patch: UpdateColumnPayload): Promise<boolean> {
    if (!currentBoard) return false;
    try {
      const saved = await api.updateColumn(columnId, patch);
      const column = currentBoard.columns.find((candidate) => candidate.id === columnId);
      if (column) {
        column.name = saved.name;
        column.position = saved.position;
        column.wip_limit = saved.wip_limit;
      }
      sortByPosition(currentBoard.columns);
      showToast('success', 'Coluna atualizada.');
      return true;
    } catch {
      showToast('error', 'Não foi possível atualizar a coluna.');
      return false;
    }
  }

  async function deleteColumn(columnId: string): Promise<boolean> {
    if (!currentBoard) return false;
    const index = currentBoard.columns.findIndex((candidate) => candidate.id === columnId);
    if (index < 0) return false;
    const column = currentBoard.columns[index];
    if (!column) return false;

    try {
      await api.deleteColumn(columnId);
      currentBoard.columns = currentBoard.columns.filter((candidate) => candidate.id !== columnId);
      const fallback = currentBoard.columns[Math.min(index, currentBoard.columns.length - 1)];
      if (focused?.columnId === columnId) {
        focused = fallback
          ? { columnId: fallback.id, cardId: fallback.cards[0]?.id ?? null }
          : null;
      }
      showToast('success', `Coluna “${column.name}” excluída.`);
      return true;
    } catch {
      showToast('error', 'Não foi possível excluir a coluna.');
      return false;
    }
  }
</script>

<svelte:window onkeydown={onWindowKeydown} onhashchange={onHashChange} />

<div class="app-shell">
  <header class="topbar">
    <div class="topbar-left">
      {#if route.view === 'board'}
        <button
          type="button"
          class="button button--ghost topbar-back"
          onclick={navigateHome}
          aria-label="Voltar para a lista de boards"
          data-testid="back-to-boards"
        >
          <span aria-hidden="true">←</span><span class="btn-label">Boards</span>
        </button>
        <a class="brand brand--compact" href="#/" aria-label="KeyBoard — início">Key<span>Board</span></a>
        {#if currentBoard}
          <span class="board-badge" data-testid="board-title" title={currentBoard.name}>
            {currentBoard.name}
          </span>
          <span class="prefix-badge" title="Prefixo dos códigos dos cards">
            {currentBoard.key_prefix}
          </span>
        {/if}
      {:else}
        <a class="brand" href="#/" aria-label="KeyBoard — início">Key<span>Board</span></a>
        <span class="tagline">Kanban keyboard-first</span>
      {/if}
    </div>

    <div class="topbar-right">
      {#if route.view === 'board' && currentBoard}
        <button
          type="button"
          class="button button--ghost"
          onclick={togglePalette}
          aria-label="Abrir paleta de comandos (Ctrl+K)"
          data-testid="open-palette"
        >
          <span aria-hidden="true">⌘</span><span class="btn-label">Paleta</span>
          <kbd class="kbd-hint">Ctrl K</kbd>
        </button>
        <button
          type="button"
          class="button button--ghost"
          onclick={openHelp}
          aria-label="Abrir ajuda de atalhos (?)"
          data-testid="open-help"
        >
          <span aria-hidden="true">?</span><span class="btn-label">Atalhos</span>
        </button>
      {/if}
      <button
        type="button"
        class="button button--ghost"
        onclick={toggleTheme}
        aria-label={theme === 'dark' ? 'Ativar tema claro' : 'Ativar tema escuro'}
        data-testid="toggle-theme"
      >
        <span aria-hidden="true">{theme === 'dark' ? '☀' : '☾'}</span>
        <span class="btn-label">{theme === 'dark' ? 'Claro' : 'Escuro'}</span>
      </button>
    </div>
  </header>

  <main class="main">
    {#if loadError}
      <section class="state-panel" role="alert" data-testid="load-error">
        <h1>Ops…</h1>
        <p class="muted">{loadError}</p>
        <div class="state-actions">
          <button type="button" class="button button--primary" onclick={() => void activateRoute()}>
            Tentar novamente
          </button>
          {#if route.view === 'board'}
            <button type="button" class="button button--ghost" onclick={navigateHome}>
              Voltar aos boards
            </button>
          {/if}
        </div>
      </section>
    {:else if loading}
      <section class="state-panel" aria-live="polite" data-testid="loading">
        <p class="muted">Carregando…</p>
      </section>
    {:else if route.view === 'home'}
      <div class="home" data-testid="home">
        <section class="hero">
          <p class="eyebrow">Kanban &amp; Scrum · teclado em primeiro lugar</p>
          <h1>Planeje no teclado.<br />Mova com as mãos.</h1>
          <p class="hero-text">
            KeyBoard é um board enxuto, com atalhos de verdade, arrastar e soltar no mouse e
            controles pensados para o toque — sem trocar de ferramenta no meio do fluxo.
          </p>
          <div class="hero-keys" aria-hidden="true">
            <kbd>h</kbd><kbd>j</kbd><kbd>k</kbd><kbd>l</kbd><kbd>Shift</kbd>+<kbd>L</kbd><kbd>c</kbd
            ><kbd>Ctrl</kbd>+<kbd>K</kbd><kbd>?</kbd>
          </div>
        </section>

        <section class="home-grid">
          <div class="panel">
            <h2>Seus boards</h2>
            {#if boards.length === 0}
              <p class="muted">
                Nenhum board ainda. Crie o primeiro ao lado ou rode
                <code>SEED_DEMO=true make dev</code> para carregar o board de demonstração.
              </p>
            {:else}
              <ul class="board-list" data-testid="board-list">
                {#each boards as board (board.id)}
                  <li>
                    <button
                      type="button"
                      class="board-tile"
                      onclick={() => navigateToBoard(board.id)}
                      data-testid="board-tile"
                      data-board-id={board.id}
                      aria-label={`Abrir board ${board.name}`}
                    >
                      <span class="board-tile-prefix">{board.key_prefix}</span>
                      <span class="board-tile-body">
                        <span class="board-tile-name">{board.name}</span>
                        <span class="board-tile-meta">Atualizado em {formatDate(board.updated_at)}</span>
                      </span>
                      <span class="board-tile-arrow" aria-hidden="true">→</span>
                    </button>
                  </li>
                {/each}
              </ul>
            {/if}
          </div>

          <div class="panel">
            <h2>Novo board</h2>
            <form class="stack-form" onsubmit={submitCreateBoard} data-testid="create-board-form">
              <label class="field">
                <span>Nome</span>
                <input
                  bind:value={newBoardName}
                  placeholder="Ex.: Meu projeto"
                  maxlength="120"
                  required
                  data-testid="create-board-name"
                />
              </label>
              <label class="field">
                <span>Prefixo dos cards <small>(opcional)</small></span>
                <input
                  bind:value={newBoardPrefix}
                  placeholder="KB"
                  maxlength="6"
                  autocapitalize="characters"
                  data-testid="create-board-prefix"
                />
              </label>
              <label class="checkbox-field">
                <input type="checkbox" bind:checked={newBoardDefaultColumns} />
                <span>Criar colunas padrão (Backlog, To Do, In Progress, Done)</span>
              </label>
              {#if boardFormError}
                <p class="form-error" role="alert">{boardFormError}</p>
              {/if}
              <button
                type="submit"
                class="button button--primary"
                disabled={creatingBoard}
                data-testid="create-board-submit"
              >
                {creatingBoard ? 'Criando…' : 'Criar board'}
              </button>
            </form>
          </div>
        </section>
      </div>
    {:else if currentBoard}
      <BoardView
        board={currentBoard}
        {focused}
        {quickCreateColumnId}
        {draggingCardId}
        onFocusCard={handleFocusCard}
        onOpenCard={openCardModal}
        onOpenQuickCreate={handleOpenQuickCreate}
        onCancelQuickCreate={cancelQuickCreate}
        onSubmitQuickCreate={submitQuickCreate}
        onMoveCardBy={(cardId, direction) => void moveCardByColumnOffset(cardId, direction)}
        onDragStartCard={(cardId) => (draggingCardId = cardId)}
        onDragEndCard={() => (draggingCardId = null)}
        onDropCard={handleDropCard}
        onCreateColumn={createColumn}
        onUpdateColumn={updateColumn}
        onDeleteColumn={deleteColumn}
        onStartTutorial={startTutorial}
      />
    {/if}
  </main>
</div>

{#if paletteOpen && currentBoard}
  <CommandPalette
    columns={currentBoard.columns}
    focusedColumnName={focusedColumnName}
    onClose={() => (paletteOpen = false)}
    onSelectCard={selectPaletteCard}
    onCreateCard={createFromPalette}
    onOpenTutorial={openTutorialFromPalette}
    onOpenHelp={openHelpFromPalette}
  />
{/if}

{#if editingCard && currentBoard}
  {#key editingCard.id}
    <CardModal
      card={editingCard}
      columns={currentBoard.columns}
      onClose={closeCardModal}
      onSave={saveCard}
      onMove={moveCardFromModal}
      onDelete={deleteCard}
    />
  {/key}
{/if}

{#if helpOpen}
  <ShortcutHelpModal onClose={closeHelp} onStartTutorial={openTutorialFromHelp} />
{/if}

{#if tutorialOpen}
  <TutorialOverlay onClose={closeTutorial} />
{/if}

{#if toast}
  <div class="toast toast--{toast.kind}" role="status" aria-live="polite" data-testid="toast">
    {toast.message}
  </div>
{/if}
