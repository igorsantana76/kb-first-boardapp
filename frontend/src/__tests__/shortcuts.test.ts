import { describe, expect, it } from 'vitest';

import {
  isEditableTarget,
  resolveShortcut,
  rowAfterVerticalMove,
  targetRowForColumn,
  type KeyInput,
  type ShortcutContext,
} from '../lib/keyboard/shortcuts';

const FREE: ShortcutContext = { editable: false, layerOpen: false };
const EDITABLE: ShortcutContext = { editable: true, layerOpen: false };
const LAYER: ShortcutContext = { editable: false, layerOpen: true };

function press(key: string, modifiers: Partial<KeyInput> = {}): KeyInput {
  return { key, ...modifiers };
}

describe('resolveShortcut — navigation', () => {
  it.each([
    ['h', 'focus-left'],
    ['ArrowLeft', 'focus-left'],
    ['l', 'focus-right'],
    ['ArrowRight', 'focus-right'],
    ['j', 'focus-down'],
    ['ArrowDown', 'focus-down'],
    ['k', 'focus-up'],
    ['ArrowUp', 'focus-up'],
  ])('%s focuses the right direction', (key, expected) => {
    expect(resolveShortcut(press(key), FREE)).toEqual({ type: expected });
  });

  it('is case-insensitive for letters (Caps Lock keeps working)', () => {
    expect(resolveShortcut(press('H'), FREE)).toEqual({ type: 'focus-left' });
    expect(resolveShortcut(press('J'), FREE)).toEqual({ type: 'focus-down' });
  });

  it('ignores unrelated keys', () => {
    for (const key of ['a', 'x', 'Tab', ' ', '1', 'F5']) {
      expect(resolveShortcut(press(key), FREE)).toBeNull();
    }
  });
});

describe('resolveShortcut — card actions', () => {
  it.each([
    ['h', 'move-card-left'],
    ['l', 'move-card-right'],
    ['j', 'move-card-down'],
    ['k', 'move-card-up'],
  ])('Shift+%s moves or reorders the focused card', (key, expected) => {
    // Browsers report the uppercase letter when Shift is held.
    expect(resolveShortcut(press(key.toUpperCase(), { shiftKey: true }), FREE)).toEqual({
      type: expected,
    });
    expect(resolveShortcut(press(key, { shiftKey: true }), FREE)).toEqual({ type: expected });
  });

  it('c opens quick-create and Enter opens the focused card', () => {
    expect(resolveShortcut(press('c'), FREE)).toEqual({ type: 'create-card' });
    expect(resolveShortcut(press('Enter'), FREE)).toEqual({ type: 'open-card' });
  });

  it('Shift+Enter and Shift+c are not shortcuts', () => {
    expect(resolveShortcut(press('Enter', { shiftKey: true }), FREE)).toBeNull();
    expect(resolveShortcut(press('C', { shiftKey: true }), FREE)).toBeNull();
  });
});

describe('resolveShortcut — palette, help and layers', () => {
  it('opens the command palette with Ctrl+K or Cmd+K', () => {
    expect(resolveShortcut(press('k', { ctrlKey: true }), FREE)).toEqual({
      type: 'toggle-palette',
    });
    expect(resolveShortcut(press('k', { metaKey: true }), FREE)).toEqual({
      type: 'toggle-palette',
    });
    expect(resolveShortcut(press('K', { ctrlKey: true, shiftKey: true }), FREE)).toBeNull();
    expect(resolveShortcut(press('k', { ctrlKey: true, altKey: true }), FREE)).toBeNull();
  });

  it('ignores other modified keys so browser/OS shortcuts keep working', () => {
    expect(resolveShortcut(press('h', { ctrlKey: true }), FREE)).toBeNull();
    expect(resolveShortcut(press('l', { metaKey: true }), FREE)).toBeNull();
    expect(resolveShortcut(press('c', { ctrlKey: true }), FREE)).toBeNull();
    expect(resolveShortcut(press('j', { altKey: true }), FREE)).toBeNull();
  });

  it('opens help with ? (Shift+/) on any keyboard layout', () => {
    expect(resolveShortcut(press('?', { shiftKey: true }), FREE)).toEqual({
      type: 'toggle-help',
    });
    expect(resolveShortcut(press('?'), FREE)).toEqual({ type: 'toggle-help' });
  });

  it('Esc closes the topmost layer', () => {
    expect(resolveShortcut(press('Escape'), LAYER)).toEqual({ type: 'close-layer' });
    expect(resolveShortcut(press('Escape'), { editable: true, layerOpen: true })).toEqual({
      type: 'close-layer',
    });
  });

  it('Esc does nothing when there is no layer open', () => {
    expect(resolveShortcut(press('Escape'), FREE)).toBeNull();
    expect(resolveShortcut(press('Escape'), EDITABLE)).toBeNull();
  });

  it('blocks every other shortcut while a layer is open', () => {
    for (const key of ['h', 'j', 'k', 'l', 'c', 'Enter', '?']) {
      expect(resolveShortcut(press(key), LAYER)).toBeNull();
    }
    expect(resolveShortcut(press('l', { shiftKey: true }), LAYER)).toBeNull();
    expect(resolveShortcut(press('k', { ctrlKey: true }), LAYER)).toBeNull();
  });

  it('only handles Esc while focus is inside an input', () => {
    for (const key of ['h', 'j', 'k', 'l', 'c', 'Enter', '?', 'Escape']) {
      expect(resolveShortcut(press(key), EDITABLE)).toBeNull();
    }
    expect(resolveShortcut(press('l', { shiftKey: true }), EDITABLE)).toBeNull();
    expect(resolveShortcut(press('k', { ctrlKey: true }), EDITABLE)).toBeNull();
    expect(resolveShortcut(press('Escape'), { editable: true, layerOpen: true })).toEqual({
      type: 'close-layer',
    });
  });
});

describe('isEditableTarget', () => {
  it('detects form controls and contenteditable hosts', () => {
    expect(isEditableTarget({ tagName: 'input' })).toBe(true);
    expect(isEditableTarget({ tagName: 'TEXTAREA' })).toBe(true);
    expect(isEditableTarget({ tagName: 'select' })).toBe(true);
    expect(isEditableTarget({ tagName: 'DIV', isContentEditable: true })).toBe(true);
    expect(
      isEditableTarget({
        tagName: 'DIV',
        getAttribute: (name: string) => (name === 'contenteditable' ? 'true' : null),
      }),
    ).toBe(true);
  });

  it('returns false for non-editable elements and non-objects', () => {
    expect(isEditableTarget({ tagName: 'BUTTON' })).toBe(false);
    expect(isEditableTarget({ tagName: 'BODY' })).toBe(false);
    expect(
      isEditableTarget({
        tagName: 'DIV',
        getAttribute: (name: string) => (name === 'contenteditable' ? 'false' : null),
      }),
    ).toBe(false);
    expect(isEditableTarget(null)).toBe(false);
    expect(isEditableTarget(undefined)).toBe(false);
    expect(isEditableTarget('input')).toBe(false);
  });
});

describe('focus grid helpers', () => {
  it('clamps the row when moving into a shorter column', () => {
    expect(targetRowForColumn(5, 2)).toBe(1);
    expect(targetRowForColumn(1, 3)).toBe(1);
    expect(targetRowForColumn(0, 1)).toBe(0);
  });

  it('lands on the first card when entering a non-empty column from its header', () => {
    expect(targetRowForColumn(-1, 3)).toBe(0);
  });

  it('focuses the column itself when the target column is empty', () => {
    expect(targetRowForColumn(2, 0)).toBe(-1);
    expect(targetRowForColumn(-1, 0)).toBe(-1);
  });

  it('moves vertically within bounds', () => {
    expect(rowAfterVerticalMove(-1, 1, 3)).toBe(0);
    expect(rowAfterVerticalMove(-1, -1, 3)).toBe(-1);
    expect(rowAfterVerticalMove(0, 1, 3)).toBe(1);
    expect(rowAfterVerticalMove(1, -1, 3)).toBe(0);
    expect(rowAfterVerticalMove(0, -1, 3)).toBe(0);
    expect(rowAfterVerticalMove(2, 1, 3)).toBe(2);
  });

  it('stays on the column when it has no cards', () => {
    expect(rowAfterVerticalMove(-1, 1, 0)).toBe(-1);
    expect(rowAfterVerticalMove(0, 1, 0)).toBe(-1);
  });
});
