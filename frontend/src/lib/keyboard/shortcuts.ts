// Centralised keyboard engine for KeyBoard.
//
// `resolveShortcut` is a pure function: it turns a keyboard event into at
// most one `ShortcutAction` (or `null`). Global shortcuts are ignored while
// focus is inside an editable element or while a layer (modal, palette,
// inline quick-create) is open — except `Esc`, which always closes the
// topmost layer so focus can be restored.

export type ShortcutAction =
  | { type: 'focus-left' }
  | { type: 'focus-right' }
  | { type: 'focus-up' }
  | { type: 'focus-down' }
  | { type: 'move-card-left' }
  | { type: 'move-card-right' }
  | { type: 'move-card-up' }
  | { type: 'move-card-down' }
  | { type: 'create-card' }
  | { type: 'open-card' }
  | { type: 'toggle-palette' }
  | { type: 'toggle-help' }
  | { type: 'close-layer' };

/** Board-level keyboard focus: a column, optionally pointing at a card. */
export interface FocusTarget {
  columnId: string;
  /** `null` means the column itself (header) is focused, e.g. an empty column. */
  cardId: string | null;
}

/** Minimal shape of a KeyboardEvent needed to resolve a shortcut. */
export interface KeyInput {
  key: string;
  ctrlKey?: boolean;
  metaKey?: boolean;
  altKey?: boolean;
  shiftKey?: boolean;
}

export interface ShortcutContext {
  /** True when the event target is an input, textarea, select or contenteditable. */
  editable: boolean;
  /** True when a modal, palette or inline input is open. */
  layerOpen: boolean;
}

interface EditableTargetLike {
  tagName?: string;
  isContentEditable?: boolean;
  getAttribute?: (name: string) => string | null;
}

const EDITABLE_TAGS = new Set(['INPUT', 'TEXTAREA', 'SELECT']);

/** True when typing must win over global shortcuts. */
export function isEditableTarget(target: unknown): boolean {
  if (!target || typeof target !== 'object') return false;

  const element = target as EditableTargetLike;
  if (element.isContentEditable === true) return true;

  const tag = element.tagName?.toUpperCase();
  if (tag && EDITABLE_TAGS.has(tag)) return true;

  if (typeof element.getAttribute === 'function') {
    const contentEditable = element.getAttribute('contenteditable');
    if (contentEditable !== null && contentEditable !== 'false') return true;
  }

  return false;
}

/**
 * Resolves a key press into a shortcut action.
 *
 * | Keys                          | Action                         |
 * |-------------------------------|--------------------------------|
 * | `h` / `ArrowLeft`             | focus previous column          |
 * | `l` / `ArrowRight`            | focus next column              |
 * | `k` / `ArrowUp`               | focus previous card            |
 * | `j` / `ArrowDown`             | focus next card                |
 * | `Shift+h` / `Shift+l`         | move focused card left/right   |
 * | `Shift+k` / `Shift+j`         | reorder focused card up/down   |
 * | `c`                           | quick-create in focused column |
 * | `Enter`                       | open focused card              |
 * | `Ctrl+K` / `Cmd+K`            | toggle command palette         |
 * | `?` (Shift+/)                 | toggle shortcut help           |
 * | `Esc`                         | close topmost layer            |
 */
export function resolveShortcut(input: KeyInput, context: ShortcutContext): ShortcutAction | null {
  const { key } = input;
  const lower = key.length === 1 ? key.toLowerCase() : key;

  // Esc closes the topmost layer even while typing inside an input.
  if (key === 'Escape') {
    return context.layerOpen ? { type: 'close-layer' } : null;
  }

  // Everything else is ignored while typing or while a layer owns the keyboard.
  if (context.editable || context.layerOpen) {
    return null;
  }

  const mod = Boolean(input.ctrlKey || input.metaKey);
  if (mod) {
    if (!input.altKey && !input.shiftKey && lower === 'k') {
      return { type: 'toggle-palette' };
    }
    return null;
  }
  if (input.altKey) {
    return null;
  }

  if (input.shiftKey) {
    switch (lower) {
      case 'h':
        return { type: 'move-card-left' };
      case 'l':
        return { type: 'move-card-right' };
      case 'j':
        return { type: 'move-card-down' };
      case 'k':
        return { type: 'move-card-up' };
      case '?':
        return { type: 'toggle-help' };
      default:
        return null;
    }
  }

  switch (lower) {
    case 'h':
    case 'ArrowLeft':
      return { type: 'focus-left' };
    case 'l':
    case 'ArrowRight':
      return { type: 'focus-right' };
    case 'j':
    case 'ArrowDown':
      return { type: 'focus-down' };
    case 'k':
    case 'ArrowUp':
      return { type: 'focus-up' };
    case 'c':
      return { type: 'create-card' };
    case 'Enter':
      return { type: 'open-card' };
    case '?':
      return { type: 'toggle-help' };
    default:
      return null;
  }
}

/**
 * Row to focus when moving horizontally into a column with `targetCardCount`
 * cards. Rows are `-1` for the column itself (empty columns) and
 * `0..count-1` for cards; the previous row is clamped so moving into a
 * shorter column lands on its last card.
 */
export function targetRowForColumn(currentRow: number, targetCardCount: number): number {
  if (targetCardCount <= 0) return -1;
  return Math.min(Math.max(currentRow, 0), targetCardCount - 1);
}

/**
 * Row after pressing `j`/`k` inside a column. From the column header (`-1`),
 * `j` enters the first card while `k` stays on the header. Never leaves
 * `[-1, cardCount - 1]`.
 */
export function rowAfterVerticalMove(currentRow: number, delta: number, cardCount: number): number {
  if (cardCount <= 0) return -1;
  if (currentRow < 0) return delta > 0 ? 0 : -1;
  return Math.min(Math.max(currentRow + delta, 0), cardCount - 1);
}

// ---- focus trap helpers for modals -----------------------------------------

const FOCUSABLE_SELECTOR = [
  'a[href]',
  'button:not([disabled])',
  'textarea:not([disabled])',
  'input:not([disabled]):not([type="hidden"])',
  'select:not([disabled])',
  '[tabindex]:not([tabindex="-1"])',
].join(', ');

/** Elements inside `container` that can receive keyboard focus via Tab. */
export function getFocusableElements(container: HTMLElement): HTMLElement[] {
  return Array.from(container.querySelectorAll<HTMLElement>(FOCUSABLE_SELECTOR)).filter(
    (element) =>
      !element.hasAttribute('hidden') &&
      element.getAttribute('aria-hidden') !== 'true' &&
      !element.hasAttribute('disabled'),
  );
}

/**
 * Keeps Tab / Shift+Tab cycling inside `container`. Call from the dialog's
 * keydown handler; `Esc` and focus restoration are handled by the app.
 */
export function trapTabKey(container: HTMLElement | null | undefined, event: KeyboardEvent): void {
  if (!container || event.key !== 'Tab') return;

  const focusable = getFocusableElements(container);
  if (focusable.length === 0) {
    event.preventDefault();
    container.focus();
    return;
  }

  const first = focusable[0];
  const last = focusable[focusable.length - 1];
  const active = document.activeElement;

  if (event.shiftKey) {
    if (active === first || !container.contains(active)) {
      event.preventDefault();
      last.focus();
    }
  } else if (active === last || !container.contains(active)) {
    event.preventDefault();
    first.focus();
  }
}
