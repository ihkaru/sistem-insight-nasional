<script lang="ts">
  import { onMount } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import { fly } from "svelte/transition";
  import ArrowLeft from "lucide-svelte/icons/arrow-left";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import LayoutGrid from "lucide-svelte/icons/layout-grid";
  import StickyNote from "lucide-svelte/icons/sticky-note";
  import Maximize2 from "lucide-svelte/icons/maximize-2";
  import Moon from "lucide-svelte/icons/moon";
  import Sun from "lucide-svelte/icons/sun";
  import DeckOverview from "@/components/deck/DeckOverview.svelte";
  import FeedbackForm from "@/components/ui/FeedbackForm.svelte";
  import { toggleColorTheme } from "@/lib/roles";
  import type { CompiledArticle } from "@/lib/types";

  interface Props {
    article: CompiledArticle;
  }

  let { article }: Props = $props();

  let current = $state(0);
  let showNotes = $state(false);
  let showOverview = $state(false);
  let theme = $state<"light" | "dark">("light");
  let touchX = 0;
  let touchY = 0;

  const total = $derived(article.slides.length);
  const slide = $derived(article.slides[current] ?? article.slides[0]);
  const progressPct = $derived(total > 0 ? (((current + 1) / total) * 100).toFixed(1) : "0");

  onMount(() => {
    theme = document.documentElement.getAttribute("data-theme") === "dark" ? "dark" : "light";
    const hashIdx = Number.parseInt(window.location.hash.replace("#slide-", ""), 10);
    if (!Number.isNaN(hashIdx) && hashIdx >= 1 && hashIdx <= total) {
      current = hashIdx - 1;
    }
  });

  function go(idx: number) {
    current = Math.max(0, Math.min(total - 1, idx));
    window.history.replaceState(null, "", `#slide-${current + 1}`);
  }

  function toggleFullscreen() {
    if (!document.fullscreenElement) {
      document.documentElement.requestFullscreen?.().catch(() => {});
    } else {
      document.exitFullscreen?.().catch(() => {});
    }
  }

  function onKeydown(ev: KeyboardEvent) {
    const tag = (ev.target instanceof HTMLElement ? ev.target.tagName : "").toLowerCase();
    if (tag === "input" || tag === "textarea" || tag === "select") return;
    if (ev.key === "ArrowRight" || ev.key === "PageDown" || ev.key === " ") {
      ev.preventDefault();
      go(current + 1);
    } else if (ev.key === "ArrowLeft" || ev.key === "PageUp") {
      ev.preventDefault();
      go(current - 1);
    } else if (ev.key === "Escape") {
      showOverview = !showOverview;
    } else if (ev.key.toLowerCase() === "p") {
      showNotes = !showNotes;
    } else if (ev.key.toLowerCase() === "f") {
      toggleFullscreen();
    }
  }
</script>

<svelte:head>
  <title>Paparan · {article.card.short_title}</title>
</svelte:head>

<svelte:window onkeydown={onKeydown} />

<div class="deck-shell">
  <div class="deck-progress" aria-hidden="true">
    <div class="deck-progress-fill" style="width: {progressPct}%;"></div>
  </div>

  <header class="deck-topbar">
    <div style="display:flex; align-items:center; gap:0.55rem; flex-wrap:wrap;">
      <Link href={`/insight/${article.card.slug}`} class="btn btn-quiet btn-compact">
        <ArrowLeft size={14} />
        <span>Mode Artikel</span>
      </Link>
      <strong style="font-family:var(--font-serif); font-size:1rem;">{article.card.short_title}</strong>
    </div>
    <div style="display:flex; align-items:center; gap:0.4rem; flex-wrap:wrap;">
      <button type="button" class="btn btn-quiet btn-compact" onclick={() => { showOverview = true; }}>
        <LayoutGrid size={14} /><span>Peta Slide</span>
      </button>
      <button type="button" class="btn btn-quiet btn-compact" onclick={() => { showNotes = !showNotes; }}>
        <StickyNote size={14} /><span>Catatan</span>
      </button>
      <button type="button" class="btn btn-quiet btn-compact" onclick={toggleFullscreen}>
        <Maximize2 size={14} /><span>Layar Penuh</span>
      </button>
      <button type="button" class="btn btn-quiet btn-compact" onclick={() => { theme = toggleColorTheme(); }}>
        {#if theme === "dark"}<Sun size={14} />{:else}<Moon size={14} />{/if}
      </button>
    </div>
  </header>

  <main
    class="deck-stage"
    aria-label="Paparan Slide"
    ontouchstart={(ev) => { if (ev.touches.length === 1) { touchX = ev.touches[0].clientX; touchY = ev.touches[0].clientY; } }}
    ontouchend={(ev) => {
      if (ev.changedTouches.length !== 1) return;
      const dx = ev.changedTouches[0].clientX - touchX;
      const dy = ev.changedTouches[0].clientY - touchY;
      if (Math.abs(dx) > 55 && Math.abs(dx) > Math.abs(dy) * 1.4) {
        go(dx < 0 ? current + 1 : current - 1);
      }
    }}
  >
    {#key slide.index}
      <section class="deck-slide kind-{slide.kind}" in:fly={{ x: 20, duration: 180 }}>
        <div class="deck-kicker">{slide.kicker}</div>
        {#if slide.kind === "cover"}
          <h1>{slide.title}</h1>
        {:else}
          <h2>{slide.title}</h2>
        {/if}
        <div class="deck-body">{@html slide.body_html}</div>

        {#if slide.kind === "feedback"}
          <FeedbackForm slug={article.card.slug} surface="deck" heading="Kirim Masukan Langsung dari Paparan" />
        {/if}
      </section>
    {/key}
  </main>

  {#if showNotes}
    <aside class="deck-notes" aria-label="Catatan Pembicara">
      <div class="mono" style="font-size:0.72rem; color:var(--brand-teal); font-weight:700; margin-bottom:0.25rem;">CATATAN PEMBICARA</div>
      <div>{slide.speaker_note}</div>
    </aside>
  {/if}

  <footer class="deck-footer">
    <button type="button" class="btn btn-compact" disabled={current === 0} onclick={() => go(current - 1)}>
      <ArrowLeft size={14} /><span>Sebelumnya</span>
    </button>
    <div class="deck-counter">{String(current + 1).padStart(2, "0")} / {String(total).padStart(2, "0")}</div>
    <button type="button" class="btn btn-primary btn-compact" disabled={current >= total - 1} onclick={() => go(current + 1)}>
      <span>Berikutnya</span><ArrowRight size={14} />
    </button>
  </footer>

  <DeckOverview
    open={showOverview}
    slides={article.slides}
    currentIndex={current}
    onJump={go}
    onClose={() => { showOverview = false; }}
  />
</div>
