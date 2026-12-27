<script lang="ts">
  import { onMount } from 'svelte';

  import { trapTabKey } from '../keyboard/shortcuts';

  interface Props {
    onClose: () => void;
    onStartTutorial: () => void;
  }

  let { onClose, onStartTutorial }: Props = $props();

  let dialogElement = $state<HTMLDivElement>();
  let closeButton = $state<HTMLButtonElement>();

  onMount(() => {
    closeButton?.focus();
  });

  const groups = [
    {
      title: 'Navegação',
      items: [
        { keys: ['h', '←'], description: 'Focar a coluna anterior' },
        { keys: ['l', '→'], description: 'Focar a próxima coluna' },
        { keys: ['k', '↑'], description: 'Focar o card acima' },
        { keys: ['j', '↓'], description: 'Focar o card abaixo' },
      ],
    },
    {
      title: 'Cards',
      items: [
        { keys: ['Shift', 'h'], description: 'Mover o card focado para a coluna anterior' },
        { keys: ['Shift', 'l'], description: 'Mover o card focado para a próxima coluna' },
        { keys: ['Shift', 'k'], description: 'Mover o card para cima na coluna' },
        { keys: ['Shift', 'j'], description: 'Mover o card para baixo na coluna' },
        { keys: ['c'], description: 'Criar card na coluna focada (digite e pressione Enter)' },
        { keys: ['Enter'], description: 'Abrir o card focado' },
      ],
    },
    {
      title: 'Camadas',
      items: [
        {
          keys: ['Ctrl', 'K'],
          description: 'Abrir ou fechar a paleta de comandos (Cmd+K no Mac)',
        },
        { keys: ['?'], description: 'Abrir esta ajuda' },
        {
          keys: ['Esc'],
          description: 'Fechar modal, paleta ou campo inline e restaurar o foco',
        },
      ],
    },
  ];

  const mouseTips = [
    'Arraste e solte cards entre colunas; solte na metade de cima ou de baixo de outro card para reordenar.',
    'Use os botões ← e → de cada card para movê-lo de coluna com um clique.',
    'No toque, toque em um card para abrir o modal e trocar a coluna pelo seletor “Coluna”.',
  ];

  function handleDialogKeydown(event: KeyboardEvent) {
    trapTabKey(dialogElement, event);
  }
</script>

<div class="modal-layer">
  <button
    type="button"
    class="modal-backdrop"
    aria-label="Fechar ajuda de atalhos"
    tabindex="-1"
    onclick={onClose}
  ></button>

  <div
    class="modal shortcuts"
    role="dialog"
    aria-modal="true"
    aria-labelledby="shortcut-help-heading"
    tabindex="-1"
    bind:this={dialogElement}
    onkeydown={handleDialogKeydown}
    data-testid="shortcut-help"
  >
    <header class="modal-header">
      <div class="modal-heading">
        <h2 id="shortcut-help-heading">Atalhos de teclado</h2>
      </div>
      <button type="button" class="icon-button" aria-label="Fechar ajuda" onclick={onClose}>✕</button>
    </header>

    <div class="shortcuts-body">
      {#each groups as group (group.title)}
        <section class="shortcut-group">
          <h3>{group.title}</h3>
          <ul class="shortcut-list">
            {#each group.items as item (item.description)}
              <li class="shortcut-row">
                <span class="shortcut-keys">
                  {#each item.keys as key, index (key)}
                    {#if index > 0}<span aria-hidden="true">+</span>{/if}
                    <kbd>{key}</kbd>
                  {/each}
                </span>
                <span>{item.description}</span>
              </li>
            {/each}
          </ul>
        </section>
      {/each}

      <section class="shortcut-tips">
        <h3>Paridade com mouse e toque</h3>
        <ul>
          {#each mouseTips as tip (tip)}
            <li>{tip}</li>
          {/each}
        </ul>
      </section>
    </div>

    <footer class="modal-header shortcuts-footer">
      <span class="muted shortcut-footer-hint">Pressione <kbd>Esc</kbd> para fechar e voltar ao card.</span>
      <div class="shortcuts-footer-actions">
        <button
          type="button"
          class="button button--ghost"
          onclick={onStartTutorial}
          data-testid="shortcut-help-tutorial"
        >
          <span aria-hidden="true">▶</span> Tutorial guiado
        </button>
        <button
          type="button"
          class="button button--primary"
          bind:this={closeButton}
          onclick={onClose}
          data-testid="shortcut-help-close"
        >
          Fechar
        </button>
      </div>
    </footer>
  </div>
</div>
