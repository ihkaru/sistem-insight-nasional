<script lang="ts">
  import { fade } from "svelte/transition";
  import X from "lucide-svelte/icons/x";
  import type { DeckSlide } from "@/lib/types";

  interface Props {
    open: boolean;
    slides: DeckSlide[];
    currentIndex: number;
    onJump: (index: number) => void;
    onClose: () => void;
  }

  let { open, slides, currentIndex, onJump, onClose }: Props = $props();
</script>

{#if open}
  <div class="deck-overview" role="dialog" aria-modal="true" aria-label="Peta Semua Slide" transition:fade={{ duration: 150 }}>
    <div style="max-width: var(--max-page); margin: 0 auto; display: flex; justify-content: space-between; align-items: center;">
      <strong style="color: #FFFFFF; font-family: var(--font-serif); font-size: 1.3rem;">
        Peta Slide ({slides.length} slide)
      </strong>
      <button type="button" class="btn btn-compact" onclick={onClose}>
        <X size={15} />
        <span>Tutup</span>
      </button>
    </div>
    <div class="deck-overview-grid">
      {#each slides as s, i (s.index)}
        <button
          type="button"
          class="overview-tile"
          class:is-current={i === currentIndex}
          onclick={() => { onJump(i); onClose(); }}
        >
          <div class="deck-kicker" style="margin-bottom: 0.3rem;">{s.index} / {s.total}</div>
          <strong style="font-family: var(--font-serif); font-size: 1rem;">{s.title}</strong>
        </button>
      {/each}
    </div>
  </div>
{/if}
