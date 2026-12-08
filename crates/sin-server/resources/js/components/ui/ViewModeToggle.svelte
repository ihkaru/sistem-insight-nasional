<script lang="ts">
  import { Link } from "@inertiajs/svelte";
  import BookOpen from "lucide-svelte/icons/book-open";
  import Presentation from "lucide-svelte/icons/presentation";

  interface Props {
    readLabel?: string;
    slideCount?: number;
    paparanLabel?: string;
    activeMode?: "read" | "paparan";
    paparanHref?: string;
    onEnterPaparan?: () => void;
    onEnterRead?: () => void;
  }

  let {
    readLabel = "Mode Halaman",
    slideCount,
    paparanLabel,
    activeMode = "read",
    paparanHref,
    onEnterPaparan,
    onEnterRead,
  }: Props = $props();

  const resolvedPaparanLabel = $derived(
    paparanLabel ?? (slideCount ? `Mode Paparan (${slideCount} Slide)` : "Mode Paparan")
  );
</script>

<div class="vmt-segmented" role="group" aria-label="Pilih mode tampilan konten">
  <button
    type="button"
    class="vmt-btn"
    class:is-active={activeMode === "read"}
    aria-pressed={activeMode === "read"}
    onclick={() => onEnterRead?.()}
  >
    <BookOpen size={14} />
    <span>{readLabel}</span>
  </button>

  {#if paparanHref}
    <Link
      href={paparanHref}
      class={`vmt-btn ${activeMode === "paparan" ? "is-active" : ""}`}
      aria-current={activeMode === "paparan" ? "page" : undefined}
    >
      <Presentation size={14} />
      <span>{resolvedPaparanLabel}</span>
    </Link>
  {:else}
    <button
      type="button"
      class="vmt-btn"
      class:is-active={activeMode === "paparan"}
      aria-pressed={activeMode === "paparan"}
      onclick={() => onEnterPaparan?.()}
    >
      <Presentation size={14} />
      <span>{resolvedPaparanLabel}</span>
    </button>
  {/if}
</div>

<style>
  .vmt-segmented {
    display: inline-flex;
    align-items: stretch;
    border: 1px solid var(--border-strong);
    border-radius: var(--radius-sm, 6px);
    overflow: hidden;
    background: var(--bg-sheet);
    box-shadow: 0 1px 2px rgba(0, 0, 0, 0.04);
    flex-shrink: 0;
  }
  .vmt-btn {
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 0.4rem;
    padding: 0.48rem 0.85rem;
    min-height: 38px;
    border: 0;
    background: transparent;
    color: var(--ink-secondary);
    font-size: 0.84rem;
    font-weight: 600;
    cursor: pointer;
    text-decoration: none;
    white-space: nowrap;
    transition: background-color 140ms ease, color 140ms ease;
  }
  .vmt-btn:hover:not(.is-active) {
    background: var(--bg-subtle, rgba(0, 0, 0, 0.04));
    color: var(--ink-primary);
  }
  .vmt-btn:focus-visible {
    outline: 2px solid var(--brand-teal);
    outline-offset: -2px;
  }
  .vmt-btn.is-active {
    background: var(--accent-fill);
    color: var(--on-accent-fill);
  }
  @media (pointer: coarse) {
    .vmt-btn {
      min-height: 44px;
      padding: 0.52rem 0.9rem;
    }
  }
</style>
