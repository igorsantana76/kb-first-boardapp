import { expect, test, type Locator, type Page } from '@playwright/test';

// Vertical Slice 001 — end-to-end suite against a freshly seeded database.
// Tests run serially (see playwright.config.ts) and share the demo board.

const SEEDED_COLUMNS = ['Backlog', 'To Do', 'In Progress', 'Done'] as const;

function column(page: Page, name: string): Locator {
  return page.locator(`[data-testid="column"][data-column-name="${name}"]`);
}

function cardByTitle(page: Page, title: string): Locator {
  return page.locator(`[data-testid="card"][data-card-title="${title}"]`);
}

function cardByCode(page: Page, code: string): Locator {
  return page.locator(`[data-testid="card"][data-card-code="${code}"]`);
}

function focusedCard(page: Page): Locator {
  return page.locator('[data-testid="card"][data-focused="true"]');
}

async function expectFocusedCardCode(page: Page, code: string): Promise<void> {
  await expect(focusedCard(page)).toHaveCount(1);
  await expect(focusedCard(page)).toHaveAttribute('data-card-code', code);
}

async function cardCodesInColumn(page: Page, name: string): Promise<(string | null)[]> {
  return column(page, name)
    .locator('[data-testid="card"]')
    .evaluateAll((elements) => elements.map((element) => element.getAttribute('data-card-code')));
}

async function openDemoBoard(page: Page): Promise<void> {
  await page.goto('/');
  const tile = page.locator('[data-testid="board-tile"]', { hasText: 'KeyBoard MVP' });
  await expect(tile).toBeVisible();
  await tile.click();
  await expect(page.getByTestId('board-columns')).toBeVisible();
  await expect(page.locator('[data-testid="column"]')).toHaveCount(SEEDED_COLUMNS.length);

  // First visit in this browser context: dismiss the guided tutorial.
  const skipTutorial = page.getByTestId('tutorial-skip');
  await expect(skipTutorial).toBeVisible();
  await skipTutorial.click();
  await expect(page.getByTestId('tutorial')).toHaveCount(0);
}

/** Presses `c`, types the title and submits with Enter. Returns the new code. */
async function createCardWithKeyboard(page: Page, title: string): Promise<string> {
  await page.keyboard.press('c');
  const input = page.getByTestId('quick-create-input');
  await expect(input).toBeFocused();
  await input.fill(title);
  await page.keyboard.press('Enter');
  const created = cardByTitle(page, title);
  await expect(created).toBeVisible();
  await expect(created).toHaveAttribute('data-focused', 'true');
  const code = await created.getAttribute('data-card-code');
  expect(code).toMatch(/^KB-\d+$/);
  return code as string;
}

function isMoveRequest(url: string, method: string): boolean {
  return url.includes('/move') && method === 'POST';
}

async function pressAndAwaitMove(page: Page, key: string): Promise<void> {
  const responsePromise = page.waitForResponse(
    (response) => isMoveRequest(response.url(), response.request().method()),
  );
  await page.keyboard.press(key);
  const response = await responsePromise;
  expect(response.ok()).toBe(true);
}

test.describe('KeyBoard — fatia vertical 001', () => {
  test('1. carrega o board demo com colunas, cards, WIP e foco inicial', async ({ page }) => {
    await openDemoBoard(page);

    await expect(page.getByTestId('board-title')).toHaveText('KeyBoard MVP');
    for (const name of SEEDED_COLUMNS) {
      await expect(column(page, name)).toBeVisible();
      await expect(column(page, name).getByTestId('card')).toHaveCount(2);
    }

    expect(await cardCodesInColumn(page, 'Backlog')).toEqual(['KB-1', 'KB-2']);
    expect(await cardCodesInColumn(page, 'To Do')).toEqual(['KB-3', 'KB-4']);
    expect(await cardCodesInColumn(page, 'In Progress')).toEqual(['KB-5', 'KB-6']);
    expect(await cardCodesInColumn(page, 'Done')).toEqual(['KB-7', 'KB-8']);

    await expect(cardByTitle(page, 'Escrever testes E2E de arrastar e soltar')).toBeVisible();

    // WIP limit indicator: In Progress has wip_limit 3 and 2 cards.
    const inProgress = column(page, 'In Progress');
    await expect(inProgress.getByTestId('wip-badge')).toContainText('2/3');
    await expect(inProgress).toHaveAttribute('data-wip-exceeded', 'false');
    await expect(column(page, 'Backlog').getByTestId('wip-badge')).toHaveCount(0);

    // Initial focus lands on the first card of the first column.
    await expectFocusedCardCode(page, 'KB-1');
  });

  test('2. cria card com o atalho c e persiste após reload', async ({ page }) => {
    await openDemoBoard(page);
    await expectFocusedCardCode(page, 'KB-1');

    const title = 'Card criado pelo teclado';
    const code = await createCardWithKeyboard(page, title);
    expect(code).toBe('KB-9');

    await expect(column(page, 'Backlog').locator('[data-testid="card"]')).toHaveCount(3);
    await expect(page.getByTestId('quick-create-input')).toHaveCount(0);

    await page.reload();
    await expect(page.locator('[data-testid="column"]')).toHaveCount(SEEDED_COLUMNS.length);
    const persisted = cardByTitle(page, title);
    await expect(persisted).toBeVisible();
    await expect(persisted).toHaveAttribute('data-card-code', code);
    await expect(column(page, 'Backlog').locator('[data-testid="card"]')).toHaveCount(3);
    // Selection is not persisted, but focus starts on the board's first card again.
    await expectFocusedCardCode(page, 'KB-1');
  });

  test('3. navega com h/j/k/l, move com Shift+l e persiste', async ({ page }) => {
    await openDemoBoard(page);
    await expectFocusedCardCode(page, 'KB-1');

    const title = 'Card para mover com o teclado';
    const code = await createCardWithKeyboard(page, title);

    // The new card is focused at the end of Backlog; Shift+l moves it to To Do.
    await pressAndAwaitMove(page, 'Shift+l');
    await expect(column(page, 'To Do').locator(`[data-testid="card"][data-card-code="${code}"]`)).toBeVisible();
    await expectFocusedCardCode(page, code);
    await expect(column(page, 'Backlog').locator(`[data-testid="card"][data-card-code="${code}"]`)).toHaveCount(0);
    await expect(column(page, 'To Do').locator('[data-testid="card"]')).toHaveCount(3);

    await page.reload();
    await expect(column(page, 'To Do').locator(`[data-testid="card"][data-card-code="${code}"]`)).toBeVisible();
    // Backlog keeps the two seeded cards plus KB-9 (created by the previous test).
    await expect(column(page, 'Backlog').locator('[data-testid="card"]')).toHaveCount(3);
    await expect(column(page, 'To Do').locator('[data-testid="card"]')).toHaveCount(3);

    // Navigation and clamping: focus starts at KB-1 (Backlog, row 0).
    await expectFocusedCardCode(page, 'KB-1');

    await page.keyboard.press('l'); // To Do row 0 -> KB-3
    await expectFocusedCardCode(page, 'KB-3');
    await page.keyboard.press('j'); // To Do row 1 -> KB-4
    await expectFocusedCardCode(page, 'KB-4');
    await page.keyboard.press('l'); // In Progress row 1 -> KB-6 (clamped to 2 cards)
    await expectFocusedCardCode(page, 'KB-6');
    await page.keyboard.press('j'); // already the last card -> stays on KB-6
    await expectFocusedCardCode(page, 'KB-6');
    await page.keyboard.press('h'); // To Do row 1 -> KB-4
    await expectFocusedCardCode(page, 'KB-4');
    await page.keyboard.press('k'); // To Do row 0 -> KB-3
    await expectFocusedCardCode(page, 'KB-3');

    // Arrow keys mirror h/j/k/l.
    await page.keyboard.press('ArrowDown');
    await expectFocusedCardCode(page, 'KB-4');
    await page.keyboard.press('ArrowRight'); // In Progress row 1 -> KB-6
    await expectFocusedCardCode(page, 'KB-6');
    await page.keyboard.press('ArrowLeft'); // To Do row 1 -> KB-4
    await expectFocusedCardCode(page, 'KB-4');
    await page.keyboard.press('ArrowUp');
    await expectFocusedCardCode(page, 'KB-3');
    await page.keyboard.press('h'); // Backlog row 0 -> KB-1
    await expectFocusedCardCode(page, 'KB-1');
    await page.keyboard.press('h'); // already the first column -> stays on KB-1
    await expectFocusedCardCode(page, 'KB-1');

    // Reorder inside the column with Shift+j / Shift+k (optimistic + persisted).
    // Backlog is [KB-1, KB-2, KB-9]: KB-1 goes down one position and back up.
    await pressAndAwaitMove(page, 'Shift+j');
    expect(await cardCodesInColumn(page, 'Backlog')).toEqual(['KB-2', 'KB-1', 'KB-9']);
    await expectFocusedCardCode(page, 'KB-1');

    await pressAndAwaitMove(page, 'Shift+k');
    expect(await cardCodesInColumn(page, 'Backlog')).toEqual(['KB-1', 'KB-2', 'KB-9']);
    await expectFocusedCardCode(page, 'KB-1');

    await page.reload();
    await expect.poll(() => cardCodesInColumn(page, 'Backlog')).toEqual(['KB-1', 'KB-2', 'KB-9']);
  });

  test('4. abre a paleta com Ctrl+K, filtra, navega e fecha com Esc', async ({ page }) => {
    await openDemoBoard(page);
    await expectFocusedCardCode(page, 'KB-1');

    await page.keyboard.press('Control+k');
    const palette = page.getByTestId('command-palette');
    await expect(palette).toBeVisible();
    const input = page.getByTestId('palette-input');
    await expect(input).toBeFocused();
    await expect(palette.getByTestId('palette-item').first()).toBeVisible();
    await expect(palette.locator('[data-testid="palette-item"][data-card-code="KB-1"]')).toBeVisible();

    // Filter by title.
    await input.fill('documentação');
    const items = palette.getByTestId('palette-item');
    await expect(items).toHaveCount(1);
    await expect(items.first()).toContainText('KB-3');
    await expect(items.first()).toContainText('Revisar documentação da API no Scalar');

    // Esc closes the palette and restores focus to the previously focused card.
    await page.keyboard.press('Escape');
    await expect(palette).toBeHidden();
    await expectFocusedCardCode(page, 'KB-1');

    // Ctrl+K toggles the palette closed as well.
    await page.keyboard.press('Control+k');
    await expect(palette).toBeVisible();
    await page.keyboard.press('Control+k');
    await expect(palette).toBeHidden();
    await expectFocusedCardCode(page, 'KB-1');

    // Filter by code and jump to the card with Enter.
    await page.keyboard.press('Control+k');
    await page.getByTestId('palette-input').fill('KB-4');
    await expect(palette.getByTestId('palette-item')).toHaveCount(1);
    await page.keyboard.press('Enter');
    await expect(palette).toBeHidden();
    await expect(focusedCard(page)).toHaveAttribute('data-card-code', 'KB-4');
    await expect(focusedCard(page)).toBeInViewport();
  });

  test.describe('mobile (390x844, toque)', () => {
    test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, isMobile: true });

    test('5. renderiza o board no celular e move card pelo seletor do modal', async ({ page }) => {
      await openDemoBoard(page);
      await expect(column(page, 'Backlog')).toBeVisible();

      // Columns scroll horizontally with snap points.
      const scroll = await page
        .getByTestId('board-columns')
        .evaluate((element) => ({ scrollWidth: element.scrollWidth, clientWidth: element.clientWidth }));
      expect(scroll.scrollWidth).toBeGreaterThan(scroll.clientWidth);

      // Tap card KB-4 in To Do -> CardModal opens.
      const target = cardByCode(page, 'KB-4');
      await target.scrollIntoViewIfNeeded();
      await target.locator('.card-main').tap();

      const modal = page.getByTestId('card-modal');
      await expect(modal).toBeVisible();
      await expect(modal.getByTestId('card-modal-code')).toHaveText('KB-4');

      // Touch sizing: the primary action is at least 44px tall.
      const saveBox = await modal.getByTestId('card-modal-save').boundingBox();
      expect(saveBox?.height ?? 0).toBeGreaterThanOrEqual(44);

      // Quick-move through the column selector (no drag-and-drop needed on touch).
      const select = modal.getByTestId('card-modal-column');
      const moveResponse = page.waitForResponse(
        (response) => isMoveRequest(response.url(), response.request().method()),
      );
      await select.selectOption({ label: 'Done' });
      expect((await moveResponse).ok()).toBe(true);

      await expect(column(page, 'Done').locator('[data-testid="card"][data-card-code="KB-4"]')).toBeAttached();
      await expect(select.locator('option:checked')).toHaveText('Done');

      // Closing the modal restores focus to the moved card.
      await modal.getByTestId('card-modal-close').tap();
      await expect(modal).toBeHidden();
      await expect(cardByCode(page, 'KB-4')).toHaveAttribute('data-focused', 'true');

      // Persisted after reload.
      await page.reload();
      await expect(column(page, 'Done').locator('[data-testid="card"][data-card-code="KB-4"]')).toBeVisible();
      await expect(column(page, 'To Do').locator('[data-testid="card"][data-card-code="KB-4"]')).toHaveCount(0);
    });
  });

  test('6. arrasta card entre colunas com o mouse e persiste', async ({ page }) => {
    await openDemoBoard(page);
    const source = column(page, 'Backlog').locator('[data-testid="card"][data-card-code="KB-2"]');
    const targetColumn = column(page, 'To Do');
    await expect(source).toBeVisible();
    await expect(targetColumn.locator('[data-testid="card"][data-card-code="KB-2"]')).toHaveCount(0);

    const moveResponse = page.waitForResponse(
      (response) => isMoveRequest(response.url(), response.request().method()),
    );
    await source.dragTo(targetColumn.locator('.column-cards'));
    expect((await moveResponse).ok()).toBe(true);

    await expect(column(page, 'To Do').locator('[data-testid="card"][data-card-code="KB-2"]')).toBeVisible();
    await expect(column(page, 'Backlog').locator('[data-testid="card"][data-card-code="KB-2"]')).toHaveCount(0);
    await expect(cardByCode(page, 'KB-2')).toHaveAttribute('data-focused', 'true');

    await page.reload();
    await expect(column(page, 'To Do').locator('[data-testid="card"][data-card-code="KB-2"]')).toBeVisible();
    await expect(column(page, 'Backlog').locator('[data-testid="card"][data-card-code="KB-2"]')).toHaveCount(0);
  });

  test('7. colinha de atalhos e tutorial guiado', async ({ page }) => {
    await page.goto('/');
    const tile = page.locator('[data-testid="board-tile"]', { hasText: 'KeyBoard MVP' });
    await expect(tile).toBeVisible();
    await tile.click();
    await expect(page.locator('[data-testid="column"]')).toHaveCount(SEEDED_COLUMNS.length);

    // First visit in this browser context: the tutorial opens by itself.
    const tutorial = page.getByTestId('tutorial');
    const nextButton = page.getByTestId('tutorial-next');
    await expect(tutorial).toBeVisible();
    await expect(page.getByTestId('tutorial-step')).toHaveText('Passo 1 de 6');
    await expect(page.getByTestId('tutorial-prev')).toBeDisabled();
    await expect(nextButton).toBeFocused();
    await expect(page.locator('.tutorial-spotlight')).toBeVisible();

    // Advance with the button, then with the keyboard (→ / ←).
    await nextButton.click();
    await expect(page.getByTestId('tutorial-step')).toHaveText('Passo 2 de 6');
    await page.keyboard.press('ArrowRight');
    await expect(page.getByTestId('tutorial-step')).toHaveText('Passo 3 de 6');
    await expect(page.getByTestId('tutorial-title')).toHaveText('Crie um card em segundos');
    await page.keyboard.press('ArrowLeft');
    await expect(page.getByTestId('tutorial-step')).toHaveText('Passo 2 de 6');

    // Esc closes it and restores focus to the active card.
    await page.keyboard.press('Escape');
    await expect(tutorial).toHaveCount(0);
    await expectFocusedCardCode(page, 'KB-1');

    // Seen flag persisted: reloading no longer auto-opens the tutorial.
    await page.reload();
    await expect(page.locator('[data-testid="column"]')).toHaveCount(SEEDED_COLUMNS.length);
    await expect(tutorial).toHaveCount(0);
    await expectFocusedCardCode(page, 'KB-1');

    // Cheat sheet: expanded by default on desktop, with every shortcut.
    const cheatsheet = page.getByTestId('cheatsheet');
    await expect(cheatsheet).toHaveAttribute('data-expanded', 'true');
    await expect(cheatsheet.getByTestId('cheatsheet-item')).toHaveCount(11);
    const expectedItems = [
      { keys: 'h ←', description: 'coluna anterior' },
      { keys: 'l →', description: 'próxima coluna' },
      { keys: 'k ↑', description: 'card acima' },
      { keys: 'j ↓', description: 'card abaixo' },
      { keys: 'Shift h/l', description: 'mover de coluna' },
      { keys: 'Shift k/j', description: 'reordenar na coluna' },
      { keys: 'c', description: 'criar card' },
      { keys: 'Enter', description: 'abrir card' },
      { keys: 'Ctrl K', description: 'paleta (⌘K no Mac)' },
      { keys: '?', description: 'ajuda completa' },
      { keys: 'Esc', description: 'fechar camada' },
    ];
    for (const expected of expectedItems) {
      const item = cheatsheet.locator(
        `[data-testid="cheatsheet-item"][data-keys="${expected.keys}"]`,
      );
      await expect(item).toContainText(expected.description);
    }

    // Collapsing the cheat sheet persists across reloads.
    await page.getByTestId('cheatsheet-toggle').click();
    await expect(cheatsheet).toHaveAttribute('data-expanded', 'false');
    await expect(page.getByTestId('cheatsheet-list')).toHaveCount(0);
    await page.reload();
    await expect(page.locator('[data-testid="column"]')).toHaveCount(SEEDED_COLUMNS.length);
    await expect(page.getByTestId('cheatsheet')).toHaveAttribute('data-expanded', 'false');
    await expect(page.getByTestId('cheatsheet-list')).toHaveCount(0);

    // Reopen the tutorial from the cheat sheet and walk to the end.
    await page.getByTestId('cheatsheet-tutorial').click();
    await expect(tutorial).toBeVisible();
    await expect(page.getByTestId('tutorial-step')).toHaveText('Passo 1 de 6');
    for (let step = 2; step <= 6; step += 1) {
      await page.getByTestId('tutorial-next').click();
      await expect(page.getByTestId('tutorial-step')).toHaveText(`Passo ${step} de 6`);
    }
    await expect(page.getByTestId('tutorial-next')).toHaveText('Concluir');
    await page.getByTestId('tutorial-next').click();
    await expect(tutorial).toHaveCount(0);
    await expectFocusedCardCode(page, 'KB-1');

    // The command palette also offers the guided tutorial.
    await page.keyboard.press('Control+k');
    const palette = page.getByTestId('command-palette');
    await expect(palette).toBeVisible();
    await expect(
      palette.locator('[data-testid="palette-item"]', { hasText: 'Abrir tutorial guiado' }),
    ).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(palette).toBeHidden();
    await expectFocusedCardCode(page, 'KB-1');
  });
});
