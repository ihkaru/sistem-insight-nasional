<script lang="ts" generics="T extends { id: string; kind: string; kicker: string; title: string; speakerNote: string }">
  import { onMount, tick, type Snippet } from "svelte";
  import ArrowLeft from "lucide-svelte/icons/arrow-left";
  import ArrowRight from "lucide-svelte/icons/arrow-right";
  import BookOpen from "lucide-svelte/icons/book-open";
  import ExternalLink from "lucide-svelte/icons/external-link";
  import LayoutGrid from "lucide-svelte/icons/layout-grid";
  import Maximize2 from "lucide-svelte/icons/maximize-2";
  import Moon from "lucide-svelte/icons/moon";
  import Pause from "lucide-svelte/icons/pause";
  import Play from "lucide-svelte/icons/play";
  import RotateCcw from "lucide-svelte/icons/rotate-ccw";
  import Sparkles from "lucide-svelte/icons/sparkles";
  import StickyNote from "lucide-svelte/icons/sticky-note";
  import Sun from "lucide-svelte/icons/sun";
  import DeckOverview from "@/components/deck/DeckOverview.svelte";
  import {
    attachSlideAutoFit,
    createDeckWheelHandler,
    lockPresentationViewport,
    resolveDeckKeyAction,
    resolveDeckSwipeAction,
  } from "@/lib/deck-navigation";
  import {
    createPresenterChannel,
    playSlideEntrance,
    withViewTransition,
    type SlideMotionKind,
  } from "@/lib/presentation-motion";
  import { toggleColorTheme } from "@/lib/roles";

  interface Props {
    channelId: string;
    deckTitle: string;
    exitLabel?: string;
    audiencePath: string;
    slides: T[];
    current: number;
    audienceOnly?: boolean;
    wideStage?: boolean;
    onChangeIndex: (idx: number) => void;
    onExit: (activeSlide: T | undefined) => void;
    renderSlide: Snippet<[T]>;
  }

  let {
    channelId,
    deckTitle,
    exitLabel = "Mode Halaman",
    audiencePath,
    slides,
    current,
    audienceOnly = false,
    wideStage = false,
    onChangeIndex,
    onExit,
    renderSlide,
  }: Props = $props();

  let showNotes = $state(false);
  let showOverview = $state(false);
  let lowPower = $state(false);
  let theme = $state<"light" | "dark">("light");
  let direction = $state<1 | -1>(1);
  let elapsedSec = $state(0);
  let timerRunning = $state(false);
  let slideRoot = $state<HTMLElement | null>(null);
  let fitBox = $state<HTMLElement | null>(null);
  let innerEl = $state<HTMLElement | null>(null);
  let stageEl = $state<HTMLElement | null>(null);
  let touchX = 0;
  let touchY = 0;
  let touchIgnored = false;
  let syncApi: { broadcast: (idx: number) => void; close: () => void } | null = null;

  const total = $derived(slides.length);
  const activeSlide = $derived(slides[current] ?? slides[0]);
  const progressPct = $derived(total > 0 ? (((current + 1) / total) * 100).toFixed(1) : "0");
  const timerLabel = $derived(
    `${String(Math.floor(elapsedSec / 60)).padStart(2, "0")}:${String(elapsedSec % 60).padStart(2, "0")}`
  );
  const overviewItems = $derived(
    slides.map((s, idx) => ({
      index: idx + 1,
      total: slides.length,
      kind: s.kind,
      kicker: s.kicker,
      title: s.title,
      body_html: "",
      speaker_note: s.speakerNote,
    }))
  );

  onMount(() => {
    theme = document.documentElement.getAttribute("data-theme") === "dark" ? "dark" : "light";
    const unlockViewport = lockPresentationViewport();
    const onWheel = createDeckWheelHandler({
      isBlocked: () => showOverview,
      onNext: () => go(current + 1),
      onPrev: () => go(current - 1),
    });
    const el = stageEl;
    const onTouchMove = (ev: TouchEvent) => {
      if (showOverview) return;
      const t = ev.target instanceof Element ? ev.target : null;
      if (t?.closest("[data-interactive-chart], .map-stage, .maplibregl-canvas-container")) return;
      ev.preventDefault();
    };
    el?.addEventListener("wheel", onWheel, { passive: false });
    el?.addEventListener("touchmove", onTouchMove, { passive: false });
    syncApi = createPresenterChannel(channelId, (idx) => {
      if (idx !== current && idx >= 0 && idx < total) {
        direction = idx >= current ? 1 : -1;
        onChangeIndex(idx);
      }
    });
    const timer = window.setInterval(() => {
      if (timerRunning) elapsedSec += 1;
    }, 1000);
    return () => {
      el?.removeEventListener("wheel", onWheel);
      el?.removeEventListener("touchmove", onTouchMove);
      unlockViewport();
      window.clearInterval(timer);
      syncApi?.close();
    };
  });

  $effect(() => {
    const slideKind = (activeSlide?.kind ?? "section") as SlideMotionKind;
    const dir = direction;
    const lp = lowPower;
    void current;
    void tick().then(() => playSlideEntrance(slideRoot, slideKind, dir, lp));
  });

  $effect(() => {
    void current;
    void activeSlide?.id;
    void showNotes;
    void audienceOnly;
    if (!slideRoot || !fitBox || !innerEl) return;
    return attachSlideAutoFit(slideRoot, fitBox, innerEl);
  });

  function go(idx: number) {
    const next = Math.max(0, Math.min(total - 1, idx));
    if (next === current) return;
    direction = next >= current ? 1 : -1;
    withViewTransition(() => {
      onChangeIndex(next);
    }, lowPower);
    syncApi?.broadcast(next);
  }

  function openAudienceWindow() {
    const sep = audiencePath.includes("?") ? "&" : "?";
    const url = `${audiencePath}${sep}mode=paparan&audiens=1#slide-${current + 1}`;
    window.open(url, `sin-audience-${channelId}`, "noopener");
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
    const act = resolveDeckKeyAction(ev.key, audienceOnly);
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

<svelte:window onkeydown={onKeydown} />

<div class="deck-shell" class:is-low-power={lowPower}>
  <div class="deck-progress" aria-hidden="true">
    <div class="deck-progress-fill" style={`width: ${progressPct}%`}></div>
  </div>

  {#if !audienceOnly}
    <header class="deck-topbar">
      <div style="display:flex; align-items:center; gap:0.45rem; min-width:0">
        <button type="button" class="btn btn-quiet btn-compact" onclick={() => onExit(activeSlide)}>
          <BookOpen size={14} /><span>{exitLabel}</span>
        </button>
        <strong class="deck-desktop-only" style="font-family:var(--font-serif); font-size:0.98rem">{deckTitle}</strong>
      </div>
      <div style="display:flex; align-items:center; gap:0.35rem; flex-wrap:nowrap">
        <button type="button" class="btn btn-quiet btn-compact" onclick={() => (showOverview = true)}>
          <LayoutGrid size={14} /><span>Peta</span>
        </button>
        <button type="button" class="btn btn-quiet btn-compact" class:is-active={showNotes} onclick={() => (showNotes = !showNotes)}>
          <StickyNote size={14} /><span>Catatan</span>
        </button>
        <button type="button" class="btn btn-quiet btn-compact deck-desktop-only" onclick={openAudienceWindow} title="Buka layar audiens tersinkronisasi">
          <ExternalLink size={14} /><span>Audiens</span>
        </button>
        <button type="button" class="btn btn-quiet btn-compact deck-desktop-only" class:is-active={lowPower} onclick={() => (lowPower = !lowPower)} title="Hemat animasi (B)">
          <Sparkles size={14} /><span>{lowPower ? "Statis" : "Animasi"}</span>
        </button>
        <button type="button" class="btn btn-quiet btn-compact deck-desktop-only" onclick={toggleFullscreen} aria-label="Layar Penuh"><Maximize2 size={14} /></button>
        <button type="button" class="btn btn-quiet btn-compact" onclick={() => (theme = toggleColorTheme())} aria-label="Ganti Tema">
          {#if theme === "dark"}<Sun size={14} />{:else}<Moon size={14} />{/if}
        </button>
      </div>
    </header>
  {/if}

  <main
    bind:this={stageEl}
    class="deck-stage"
    aria-label={`Mode Paparan · ${deckTitle}`}
    ontouchstart={(ev) => {
      const t = ev.target instanceof Element ? ev.target : null;
      touchIgnored = Boolean(t?.closest("[data-interactive-chart], .map-stage, .maplibregl-canvas-container"));
      if (!touchIgnored && ev.touches.length === 1) {
        touchX = ev.touches[0].clientX;
        touchY = ev.touches[0].clientY;
      }
    }}
    ontouchend={(ev) => {
      if (touchIgnored || ev.changedTouches.length !== 1) return;
      const dx = ev.changedTouches[0].clientX - touchX;
      const dy = ev.changedTouches[0].clientY - touchY;
      const act = resolveDeckSwipeAction(dx, dy);
      if (act === "next") go(current + 1);
      else if (act === "prev") go(current - 1);
    }}
  >
    {#if activeSlide}
      {#key activeSlide.id}
        <section class={`deck-slide kind-${activeSlide.kind}`} class:is-wide={wideStage} bind:this={slideRoot}>
          <div class="deck-fit-box" bind:this={fitBox}>
            <div class="deck-slide-inner" bind:this={innerEl}>
              {@render renderSlide(activeSlide)}
            </div>
          </div>
        </section>
      {/key}
    {/if}
  </main>

  {#if !audienceOnly && showNotes && activeSlide}
    <aside class="deck-notes" aria-label="Catatan Pembicara dan Timer">
      <div style="display:flex; justify-content:space-between; align-items:center; gap:0.5rem; flex-wrap:wrap; margin-bottom:0.35rem">
        <span class="mono" style="font-size:0.74rem; color:var(--brand-teal); font-weight:700">
          CATATAN PEMBICARA · SLIDE {current + 1}/{total}
        </span>
        <div style="display:flex; align-items:center; gap:0.35rem">
          <span class="mono" style="font-size:0.8rem; font-weight:700">{timerLabel}</span>
          <button type="button" class="btn btn-quiet btn-compact" onclick={() => (timerRunning = !timerRunning)}>
            {#if timerRunning}<Pause size={12} />{:else}<Play size={12} />{/if}
          </button>
          <button type="button" class="btn btn-quiet btn-compact" onclick={() => { timerRunning = false; elapsedSec = 0; }}>
            <RotateCcw size={12} />
          </button>
        </div>
      </div>
      <div>{activeSlide.speakerNote}</div>
    </aside>
  {/if}

  {#if !audienceOnly}
    <footer class="deck-footer">
      <button type="button" class="btn btn-compact" disabled={current === 0} onclick={() => go(current - 1)}>
        <ArrowLeft size={14} /><span>Sebelumnya</span>
      </button>
      <div class="deck-counter">
        {String(current + 1).padStart(2, "0")} / {String(total).padStart(2, "0")}
        <span class="deck-desktop-only" style="font-weight:400; color:var(--ink-muted); margin-left:0.5rem; font-size:0.74rem">← → / geser kiri-kanan · ESC peta · P catatan</span>
      </div>
      <button type="button" class="btn btn-primary btn-compact" disabled={current >= total - 1} onclick={() => go(current + 1)}>
        <span>Berikutnya</span><ArrowRight size={14} />
      </button>
    </footer>
  {/if}

  <DeckOverview
    open={showOverview}
    slides={overviewItems}
    currentIndex={current}
    onJump={go}
    onClose={() => (showOverview = false)}
  />
</div>
