<script lang="ts">
  // Compact always-available shortcut reference ("colinha") shown in the
  // bottom-right corner of the board footer. It is NOT a layer: shortcuts and
  // focus keep working normally while it is visible.

  interface Props {
    onStartTutorial: () => void;
  }

  let { onStartTutorial }: Props = $props();

  interface CheatItem {
    keys: string[];
    description: string;
  }

  const items: CheatItem[] = [
    { keys: ['h', '←'], description: 'coluna anterior' },
    { keys: ['l', '→'], description: 'próxima coluna' },
    { keys: ['k', '↑'], description: 'card acima' },
    { keys: ['j', '↓'], description: 'card abaixo' },
    { keys: ['Shift', 'h/l'], description: 'mover de coluna' },
    { keys: ['Shift', 'k/j'], description: 'reordenar na coluna' },
    { keys: ['c'], description: 'criar card' },
    { keys: ['Enter'], description: 'abrir card' },
    { keys: ['Ctrl', 'K'], description: 'paleta (⌘K no Mac)' },
    { keys: ['?'], description: 'ajuda completa' },
    { keys: ['Esc'], description: 'fechar camada' },
  ];

  const STORAGE_KEY = 'kb-cheatsheet-collapsed';

  function initialCollapsed(): boolean {
    try {
      const stored = localStorage.getItem(STORAGE_KEY);
      if (stored === '1') return true;
      if (stored === '0') return false;
    } catch {
      // Storage unavailable: fall back to the viewport heuristic.
    }
    return window.matchMedia('(max-width: 720px)').matches;
  }

  let collapsed = $state(initialCollapsed());

  function toggle() {
    collapsed = !collapsed;
    try {
      localStorage.setItem(STORAGE_KEY, collapsed ? '1' : '0');
    } catch {
      // Ignore storage failures; the toggle still works for this session.
    }
  }
</script>

<aside
  class="cheatsheet"
  data-testid="cheatsheet"
  data-expanded={collapsed ? 'false' : 'true'}
  aria-label="Colinha de atalhos de teclado"
>
  <div class="cheatsheet-header">
    <span class="cheatsheet-title">
      <span aria-hidden="true">⌨</span> Colinha de atalhos
    </span>
    <div class="cheatsheet-header-actions">
      <button
        type="button"
        class="button button--ghost button--small"
        onclick={onStartTutorial}
        data-testid="cheatsheet-tutorial"
      >
        <span aria-hidden="true">▶</span> Tutorial
      </button>
      <button
        type="button"
        class="icon-button"
        aria-expanded={!collapsed}
        aria-controls="cheatsheet-list"
        aria-label={collapsed ? 'Expandir colinha de atalhos' : 'Recolher colinha de atalhos'}
        title={collapsed ? 'Expandir colinha' : 'Recolher colinha'}
        onclick={toggle}
        data-testid="cheatsheet-toggle"
      >
        {collapsed ? '▴' : '▾'}
      </button>
    </div>
  </div>

  {#if !collapsed}
    <ul class="cheatsheet-list" id="cheatsheet-list" data-testid="cheatsheet-list">
      {#each items as item (item.description)}
        <li
          class="cheatsheet-item"
          data-testid="cheatsheet-item"
          data-keys={item.keys.join(' ')}
        >
          <span class="cheatsheet-keys">
            {#each item.keys as key (key)}<kbd>{key}</kbd>{/each}
          </span>
          <span class="cheatsheet-desc">{item.description}</span>
        </li>
      {/each}
    </ul>
  {/if}
</aside>
