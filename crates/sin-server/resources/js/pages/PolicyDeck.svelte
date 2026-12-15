<script lang="ts">
  import { onMount, tick } from "svelte";
  import { Link } from "@inertiajs/svelte";
  import ArrowLeft from "lucide-svelte/icons/arrow-left";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import LayoutGrid from "lucide-svelte/icons/layout-grid";
  import StickyNote from "lucide-svelte/icons/sticky-note";
  import Maximize2 from "lucide-svelte/icons/maximize-2";
  import Moon from "lucide-svelte/icons/moon";
  import Sparkles from "lucide-svelte/icons/sparkles";
  import Sun from "lucide-svelte/icons/sun";
  import Badge from "@/components/ui/Badge.svelte";
  import {
    createDeckWheelHandler,
    lockPresentationViewport,
    resolveDeckKeyAction,
    resolveDeckSwipeAction,
  } from "@/lib/deck-navigation";
  import { playSlideEntrance, withViewTransition } from "@/lib/presentation-motion";
  import { toggleColorTheme } from "@/lib/roles";
  import type { PolicyBriefReport } from "@/lib/policy-types";

  interface Props {
    brief: PolicyBriefReport;
  }

  let { brief }: Props = $props();
  let current = $state(0);
  let direction = $state<1 | -1>(1);
  let showNotes = $state(false);
  let showOverview = $state(false);
  let lowPower = $state(false);
  let theme = $state<"light" | "dark">("light");
  let stageRoot = $state<HTMLElement | null>(null);
  let mainEl = $state<HTMLElement | null>(null);
  let touchX = 0;
  let touchY = 0;

  const total = $derived(brief.slides.length);
  const slide = $derived(brief.slides[current] ?? brief.slides[0]);
  const progressPct = $derived(total > 0 ? (((current + 1) / total) * 100).toFixed(1) : "0");
  const totalMinutes = $derived(brief.slides.reduce((acc, s) => acc + s.duration_min, 0));

  onMount(() => {
    theme = document.documentElement.getAttribute("data-theme") === "dark" ? "dark" : "light";
    const unlockViewport = lockPresentationViewport();
    const onWheel = createDeckWheelHandler({
      isBlocked: () => showOverview,
      onNext: () => go(current + 1),
      onPrev: () => go(current - 1),
    });
    const el = mainEl;
    const onTouchMove = (ev: TouchEvent) => {
      if (!showOverview) ev.preventDefault();
    };
    el?.addEventListener("wheel", onWheel, { passive: false });
    el?.addEventListener("touchmove", onTouchMove, { passive: false });
    const hashIdx = Number.parseInt(window.location.hash.replace("#slide-", ""), 10);
    if (!Number.isNaN(hashIdx) && hashIdx >= 1 && hashIdx <= total) {
      current = hashIdx - 1;
    }
    return () => {
      el?.removeEventListener("wheel", onWheel);
      el?.removeEventListener("touchmove", onTouchMove);
      unlockViewport();
    };
  });

  $effect(() => {
    const dir = direction;
    const lp = lowPower;
    void current;
    void tick().then(() => {
      playSlideEntrance(stageRoot, "policy", dir, lp);
    });
  });

  function go(idx: number) {
    const next = Math.max(0, Math.min(total - 1, idx));
    if (next === current) return;
    direction = next >= current ? 1 : -1;
    withViewTransition(() => {
      current = next;
    }, lowPower);
    window.history.replaceState(null, "", `#slide-${next + 1}`);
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
    const act = resolveDeckKeyAction(ev.key, false);
    if (!act) return;
    if (act === "block") { ev.preventDefault(); return; }
    if (act === "next") { ev.preventDefault(); go(current + 1); }
    else if (act === "prev") { ev.preventDefault(); go(current - 1); }
    else if (act === "first") { ev.preventDefault(); go(0); }
    else if (act === "last") { ev.preventDefault(); go(total - 1); }
    else if (act === "overview") showOverview = !showOverview;
    else if (act === "notes") showNotes = !showNotes;
    else if (act === "low_power") lowPower = !lowPower;
    else if (act === "fullscreen") toggleFullscreen();
  }
</script>

<svelte:head>
  <title>Paparan 15 Menit Kebijakan Kesejahteraan · {brief.ref_area_name}</title>
</svelte:head>

<svelte:window onkeydown={onKeydown} />

<div
  class="deck-shell"
  class:is-low-power={lowPower}
  role="region"
  aria-label="Paparan 15 Menit Kebijakan Kesejahteraan"
  ontouchstart={(e) => {
    touchX = e.touches[0]?.clientX ?? 0;
    touchY = e.touches[0]?.clientY ?? 0;
  }}
  ontouchend={(e) => {
    const dx = (e.changedTouches[0]?.clientX ?? 0) - touchX;
    const dy = (e.changedTouches[0]?.clientY ?? 0) - touchY;
    const act = resolveDeckSwipeAction(dx, dy);
    if (act === "next") go(current + 1);
    else if (act === "prev") go(current - 1);
  }}
>
  <div class="deck-progress" aria-hidden="true">
    <div class="deck-progress-fill" style={`width: ${progressPct}%`}></div>
  </div>

  <header class="deck-topbar">
    <div style="display: flex; align-items: center; gap: 0.55rem; flex-wrap: wrap">
      <Link href="/kebijakan" class="btn btn-quiet btn-compact">
        <ArrowLeft size={14} />
        <span>Mode Ringkasan Kebijakan</span>
      </Link>
      <strong style="font-family: var(--font-serif); font-size: 1rem">
        Paparan 5 Kebijakan Kesejahteraan · {totalMinutes} Menit
      </strong>
    </div>
    <div style="display: flex; align-items: center; gap: 0.4rem; flex-wrap: wrap">
      <button type="button" class="btn btn-quiet btn-compact" onclick={() => (showOverview = !showOverview)}>
        <LayoutGrid size={14} /><span>Peta Slide (ESC)</span>
      </button>
      <button type="button" class="btn btn-quiet btn-compact" onclick={() => (showNotes = !showNotes)}>
        <StickyNote size={14} /><span>Catatan Pembicara (P)</span>
      </button>
      <button type="button" class="btn btn-quiet btn-compact" class:is-active={lowPower} onclick={() => (lowPower = !lowPower)}>
        <Sparkles size={14} /><span>{lowPower ? "Statis" : "Animasi"}</span>
      </button>
      <button type="button" class="btn btn-quiet btn-compact" onclick={toggleFullscreen}>
        <Maximize2 size={14} /><span>Layar Penuh</span>
      </button>
      <button type="button" class="btn btn-quiet btn-compact" onclick={() => (theme = toggleColorTheme())}>
        {#if theme === "dark"}<Sun size={14} />{:else}<Moon size={14} />{/if}
      </button>
    </div>
  </header>

  <main bind:this={mainEl} class="deck-stage" style="padding: 1rem">
    {#if showOverview}
      <section class="container" style="max-width: 1080px">
        <h2 style="margin: 0 0 0.85rem; font-family: var(--font-serif)">Peta {total} Slide Paparan Keputusan</h2>
        <div class="policy-signal-grid">
          {#each brief.slides as s, idx (s.id)}
            <button
              type="button"
              class="policy-signal-card"
              style="text-align: left; cursor: pointer"
              onclick={() => {
                go(idx);
                showOverview = false;
              }}
            >
              <div style="display: flex; justify-content: space-between; width: 100%; font-size: 0.76rem; color: var(--ink-muted)">
                <span>Slide {idx + 1} · {s.section}</span>
                <span>~{s.duration_min} mnt</span>
              </div>
              <div class="policy-signal-figure">{s.big_number}</div>
              <strong style="font-size: 0.92rem; color: var(--ink-primary)">{s.title}</strong>
            </button>
          {/each}
        </div>
      </section>
    {:else if slide}
      {#key slide.id}
      <article class="policy-deck-stage" bind:this={stageRoot}>
        <div class="policy-deck-metric">
          <div style="display: flex; gap: 0.4rem; flex-wrap: wrap">
            <Badge tone="neutral">{slide.section}</Badge>
            <Badge tone="warn">~{slide.duration_min} menit</Badge>
          </div>
          <div class="policy-deck-bignum">{slide.big_number}</div>
          <p style="margin: 0; font-size: 0.92rem; color: var(--ink-secondary); line-height: 1.45">
            {slide.big_number_label}
          </p>
          <div style="margin-top: 0.5rem; font-size: 0.82rem; font-weight: 700; color: var(--brand-teal)">
            {slide.owner_line}
          </div>
        </div>

        <div style="display: flex; flex-direction: column; gap: 0.75rem">
          <span class="kicker">{slide.kicker}</span>
          <h1 style="margin: 0; font-family: var(--font-serif); font-size: clamp(1.45rem, 2.5vw, 2.05rem); line-height: 1.2">
            {slide.title}
          </h1>
          <p style="margin: 0; font-size: 1rem; line-height: 1.55; color: var(--ink-primary)">
            {slide.takeaway}
          </p>
          <ul style="margin: 0.2rem 0 0; padding-left: 1.15rem; display: flex; flex-direction: column; gap: 0.45rem; font-size: 0.95rem; line-height: 1.5">
            {#each slide.bullets as item (item)}
              <li>{item}</li>
            {/each}
          </ul>
          <footer class="data-source-footer" style="margin-top: 0.4rem">
            <strong>Sumber:</strong> {slide.source_citation}
          </footer>
        </div>
      </article>
      {/key}

      {#if showNotes}
        <aside class="welfare-panel" style="max-width: 1080px; width: 100%; margin: 0.85rem auto 0">
          <strong style="font-size: 0.86rem; color: var(--brand-teal)">Catatan Pembicara (Slide {current + 1}/{total}):</strong>
          <ul style="margin: 0.4rem 0 0; padding-left: 1.15rem; font-size: 0.86rem; line-height: 1.48">
            {#each slide.speaker_notes as note (note)}
              <li>{note}</li>
            {/each}
          </ul>
        </aside>
      {/if}
    {/if}
  </main>

  <footer class="deck-topbar" style="border-top: 1px solid var(--border-rule); border-bottom: none">
    <button type="button" class="btn btn-quiet btn-compact" disabled={current === 0} onclick={() => go(current - 1)}>
      <ArrowLeft size={14} /><span>Sebelumnya</span>
    </button>
    <span style="font-family: var(--font-mono); font-size: 0.84rem; color: var(--ink-muted)">
      Slide {current + 1} / {total} · Gunakan ← → · P catatan · ESC peta
    </span>
    <button type="button" class="btn btn-primary btn-compact" disabled={current >= total - 1} onclick={() => go(current + 1)}>
      <span>Berikutnya</span><ArrowRight size={14} />
    </button>
  </footer>
</div>
