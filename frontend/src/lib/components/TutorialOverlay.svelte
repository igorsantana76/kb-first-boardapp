<script lang="ts">
  // Guided onboarding tour. A spotlight rectangle highlights a real element of
  // the board while a small dialog explains what to do; the card is placed on
  // the opposite half of the window so it never covers the highlighted target.
  // It behaves like any other layer: Esc closes it (global handler), Tab is
  // trapped, and closing restores focus to the active card.

  import { onMount, tick } from 'svelte';

  import { trapTabKey } from '../keyboard/shortcuts';

  interface Props {
    onClose: () => void;
  }

  let { onClose }: Props = $props();

  interface TutorialStep {
    title: string;
    text: string;
    keys: string[];
    target: string | null;
  }

  const steps: TutorialStep[] = [
    {
      title: 'Navegue com o teclado',
      text: 'O card com anel azul é o card focado. Use h / ← e l / → para trocar de coluna, e j / ↓ e k / ↑ para andar entre os cards.',
      keys: ['h', 'l', 'j', 'k', '←', '→', '↑', '↓'],
      target: '[data-testid="card"][data-focused="true"]',
    },
    {
      title: 'Mova e reordene cards',
      text: 'Com um card focado, Shift+l e Shift+h movem para a próxima ou anterior coluna. Shift+j e Shift+k reordenam dentro da coluna. Se a API falhar, tudo volta ao lugar.',
      keys: ['Shift+l', 'Shift+h', 'Shift+j', 'Shift+k'],
      target: '[data-testid="card"][data-focused="true"]',
    },
    {
      title: 'Crie um card em segundos',
      text: 'Pressione c para abrir o campo de criação na coluna focada — ou clique em “+ Adicionar card”. Digite o título e pressione Enter.',
      keys: ['c', 'Enter'],
      target: '[data-testid="add-card-button"]',
    },
    {
      title: 'Abra e edite o card',
      text: 'Pressione Enter (ou clique/toque no card) para abrir o card focado: edite título, descrição, prioridade, troque de coluna ou exclua.',
      keys: ['Enter'],
      target: '[data-testid="card"][data-focused="true"]',
    },
    {
      title: 'Paleta de comandos',
      text: 'Ctrl+K (ou Cmd+K no Mac) abre a paleta: busque por título ou código, pule para um card, crie outro card ou abra a ajuda.',
      keys: ['Ctrl+K'],
      target: '[data-testid="open-palette"]',
    },
    {
      title: 'Colinha e ajuda',
      text: 'A colinha no canto inferior mostra todos os atalhos o tempo todo — recolha ou expanda quando quiser. Pressione ? para a ajuda completa e Esc para fechar qualquer camada e voltar ao card focado.',
      keys: ['?', 'Esc'],
      target: '[data-testid="cheatsheet"]',
    },
  ];

  interface SpotlightRect {
    top: number;
    left: number;
    width: number;
    height: number;
  }

  let stepIndex = $state(0);
  let spotlight = $state<SpotlightRect | null>(null);
  let placement = $state<'top' | 'bottom'>('bottom');
  let cardElement = $state<HTMLDivElement>();
  let primaryButton = $state<HTMLButtonElement>();

  const step = $derived(steps[stepIndex] ?? steps[0]);
  const isLast = $derived(stepIndex >= steps.length - 1);

  function measure() {
    const current = steps[stepIndex];
    if (!current?.target) {
      spotlight = null;
      placement = 'bottom';
      return;
    }

    const target = document.querySelector<HTMLElement>(current.target);
    if (!target) {
      spotlight = null;
      placement = 'bottom';
      return;
    }

    target.scrollIntoView({ block: 'nearest', inline: 'nearest' });
    const rect = target.getBoundingClientRect();
    const padding = 4;

    spotlight = {
      top: Math.max(2, rect.top - padding),
      left: Math.max(2, rect.left - padding),
      width: rect.width + padding * 2,
      height: rect.height + padding * 2,
    };

    // Put the dialog on the opposite half of the window.
    placement = rect.top + rect.height / 2 > window.innerHeight / 2 ? 'top' : 'bottom';
  }

  // Re-measure and re-focus the primary action after every step render.
  $effect(() => {
    void stepIndex;
    void tick().then(() => {
      measure();
      primaryButton?.focus();
    });
  });

  onMount(() => {
    window.addEventListener('resize', measure);
    return () => window.removeEventListener('resize', measure);
  });

  function next() {
    if (stepIndex >= steps.length - 1) {
      onClose();
      return;
    }
    stepIndex += 1;
  }

  function previous() {
    if (stepIndex > 0) stepIndex -= 1;
  }

  function handleKeydown(event: KeyboardEvent) {
    if (event.key === 'ArrowRight') {
      event.preventDefault();
      event.stopPropagation();
      next();
      return;
    }
    if (event.key === 'ArrowLeft') {
      event.preventDefault();
      event.stopPropagation();
      previous();
      return;
    }
    trapTabKey(cardElement, event);
  }
</script>

<div class="tutorial-layer" data-testid="tutorial-layer">
  <div class="tutorial-catcher" aria-hidden="true"></div>

  {#if spotlight}
    <div
      class="tutorial-spotlight"
      aria-hidden="true"
      style={`top: ${spotlight.top}px; left: ${spotlight.left}px; width: ${spotlight.width}px; height: ${spotlight.height}px;`}
    ></div>
  {/if}

  <div
    class="tutorial-card"
    role="dialog"
    aria-modal="true"
    aria-labelledby="tutorial-title"
    aria-describedby="tutorial-text"
    tabindex="-1"
    data-placement={placement}
    data-testid="tutorial"
    bind:this={cardElement}
    onkeydown={handleKeydown}
  >
    <div class="tutorial-meta">
      <span data-testid="tutorial-step">Passo {stepIndex + 1} de {steps.length}</span>
      <span class="tutorial-dots" aria-hidden="true">
        {#each steps as _step, index (index)}
          <span class="tutorial-dot" data-active={index === stepIndex ? 'true' : 'false'}></span>
        {/each}
      </span>
    </div>

    <h2 class="tutorial-title" id="tutorial-title" data-testid="tutorial-title">{step.title}</h2>
    <p class="tutorial-text" id="tutorial-text">{step.text}</p>

    <div class="tutorial-keys">
      <span class="sr-only">Teclas deste passo:</span>
      {#each step.keys as key (key)}<kbd>{key}</kbd>{/each}
    </div>

    <div class="tutorial-actions">
      <button
        type="button"
        class="button button--ghost button--small"
        onclick={onClose}
        data-testid="tutorial-skip"
      >
        Pular tutorial
      </button>
      <span class="spacer"></span>
      <button
        type="button"
        class="button button--ghost button--small"
        onclick={previous}
        disabled={stepIndex === 0}
        data-testid="tutorial-prev"
      >
        Anterior
      </button>
      <button
        type="button"
        class="button button--primary button--small"
        bind:this={primaryButton}
        onclick={next}
        data-testid="tutorial-next"
      >
        {isLast ? 'Concluir' : 'Próximo →'}
      </button>
    </div>
  </div>
</div>
