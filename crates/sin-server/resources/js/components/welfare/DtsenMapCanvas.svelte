<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import DtsenCanvasFallbackMap from "@/components/welfare/DtsenCanvasFallbackMap.svelte";
  import type { DtsenPriorityVillageRow } from "@/lib/welfare-live-types";
  import {
    MEMPAWAH_BOUNDS,
    isWebGL2Supported,
    type DtsenMapMetricId,
    type SlsFeatureInfo,
  } from "@/lib/dtsen-map-helpers";
  import { applyMetricStates } from "@/lib/dtsen-map-layers";
  import {
    bootMapLibreInstance,
    fetchMempawahBaseGeo,
    type BootMapLibreHandle,
  } from "@/lib/dtsen-map-runtime";

  interface Props {
    villages: DtsenPriorityVillageRow[];
    activeMetric: DtsenMapMetricId;
    selectedDesaCode: string | null;
    selectedSlsId: string | null;
    showSlsLayer: boolean;
    resetTrigger: number;
    onPickFeature: (desaCode: string, sls: SlsFeatureInfo | null) => void;
    onSlsSummary: (summary: { count: number; kk: number; usaha: number } | null) => void;
  }

  let {
    villages,
    activeMetric,
    selectedDesaCode,
    selectedSlsId,
    showSlsLayer,
    resetTrigger,
    onPickFeature,
    onSlsSummary,
  }: Props = $props();

  let hostEl = $state<HTMLDivElement | null>(null);
  let status = $state<"idle" | "loading" | "ready" | "error">("idle");
  let renderMode = $state<"webgl" | "canvas2d">("webgl");
  let errorMsg = $state<string | null>(null);
  let usingOfflineBase = $state(false);
  let hoveredText = $state<string | null>(null);
  let layersReady = $state(false);
  let desaFcState = $state<any>(null);
  let kecFcState = $state<any>(null);
  let activeSlsFc = $state<any>(null);

  let handle: BootMapLibreHandle | null = null;
  let destroyed = false;
  let slsFetchSeq = 0;
  let lastSelectedDesaId: string | null = null;
  let lastSelectedSlsId: string | null = null;
  let desaBboxes = new Map<string, [number, number, number, number]>();
  const slsCache = new Map<string, any>();

  const villageByCode = $derived(new Map(villages.map((v) => [v.bps_code, v])));

  async function syncSlsOverlay(code: string | null, visible: boolean) {
    const seq = ++slsFetchSeq;
    const map = handle?.map;
    if (!code || !visible) {
      activeSlsFc = null;
      if (map && layersReady && map.getSource("sls-src")) {
        map.getSource("sls-src").setData({ type: "FeatureCollection", features: [] });
      }
      onSlsSummary(null);
      return;
    }
    let fc = slsCache.get(code);
    if (!fc) {
      try {
        const res = await fetch(`/api/v1/geo/mempawah/sls?iddesa=${encodeURIComponent(code)}`);
        if (!res.ok) return;
        fc = await res.json();
        slsCache.set(code, fc);
      } catch {
        return;
      }
    }
    if (destroyed || seq !== slsFetchSeq) return;
    activeSlsFc = fc;
    if (map && layersReady && map.getSource("sls-src")) {
      map.getSource("sls-src").setData(fc);
    }
    const meta = fc.metadata ?? {};
    onSlsSummary({
      count: Number(meta.sls_count ?? fc.features?.length ?? 0),
      kk: Number(meta.total_kk_wilkerstat ?? 0),
      usaha: Number(meta.total_usaha_wilkerstat ?? 0),
    });
  }

  async function initMap() {
    if (!hostEl || status !== "idle") return;
    status = "loading";
    try {
      const geo = await fetchMempawahBaseGeo();
      if (destroyed) return;
      desaFcState = geo.desaFc;
      kecFcState = geo.kecFc;
      desaBboxes = geo.desaBboxes;

      if (!isWebGL2Supported()) {
        renderMode = "canvas2d";
        status = "ready";
        if (selectedDesaCode) void syncSlsOverlay(selectedDesaCode, showSlsLayer);
        return;
      }

      handle = await bootMapLibreInstance({
        container: hostEl,
        desaFc: geo.desaFc,
        kecFc: geo.kecFc,
        getVillages: () => villages,
        getActiveMetric: () => activeMetric,
        getVillageByCode: (id) => villageByCode.get(id),
        isDestroyed: () => destroyed,
        onLayersReady: (_map, offline) => {
          usingOfflineBase = offline;
          layersReady = true;
          status = "ready";
        },
        onWebGLContextLost: () => {
          handle?.cleanup();
          handle = null;
          layersReady = false;
          renderMode = "canvas2d";
          status = "ready";
          if (selectedDesaCode) void syncSlsOverlay(selectedDesaCode, showSlsLayer);
        },
        onHoverText: (t) => (hoveredText = t),
        onPickFeature,
      });
    } catch (err) {
      if (desaFcState && kecFcState) {
        renderMode = "canvas2d";
        status = "ready";
      } else {
        status = "error";
        errorMsg = err instanceof Error ? err.message : "Gagal memuat peta interaktif";
      }
    }
  }

  onMount(() => {
    if (!hostEl) return;
    if (typeof IntersectionObserver === "undefined") {
      void initMap();
      return;
    }
    const io = new IntersectionObserver(
      (entries) => {
        if (entries.some((e) => e.isIntersecting)) {
          io.disconnect();
          void initMap();
        }
      },
      { rootMargin: "260px" }
    );
    io.observe(hostEl);
    return () => io.disconnect();
  });

  $effect(() => {
    if (handle?.map && layersReady) applyMetricStates(handle.map, villages, activeMetric);
  });

  $effect(() => {
    const code = selectedDesaCode;
    const show = showSlsLayer;
    if (renderMode === "canvas2d" && status === "ready") {
      void syncSlsOverlay(code, show);
      return;
    }
    const map = handle?.map;
    if (!map || !layersReady || !map.getSource("desa-src")) return;
    const desaChanged = code !== lastSelectedDesaId;
    if (lastSelectedDesaId && desaChanged) {
      map.setFeatureState({ source: "desa-src", id: lastSelectedDesaId }, { selected: false });
    }
    if (code) {
      map.setFeatureState({ source: "desa-src", id: code }, { selected: true });
      if (desaChanged) {
        const bb = desaBboxes.get(code);
        if (bb) {
          map.fitBounds(
            [
              [bb[0], bb[1]],
              [bb[2], bb[3]],
            ],
            { padding: 36, maxZoom: 14.2, duration: 550 }
          );
        }
      }
    }
    lastSelectedDesaId = code;
    void syncSlsOverlay(code, show);
  });

  $effect(() => {
    const slsId = selectedSlsId;
    const map = handle?.map;
    if (!map || !layersReady || !map.getSource("sls-src")) return;
    if (lastSelectedSlsId && lastSelectedSlsId !== slsId) {
      map.setFeatureState({ source: "sls-src", id: lastSelectedSlsId }, { selected: false });
    }
    if (slsId) {
      map.setFeatureState({ source: "sls-src", id: slsId }, { selected: true });
    }
    lastSelectedSlsId = slsId;
  });

  $effect(() => {
    const map = handle?.map;
    if (resetTrigger > 0 && map && layersReady) {
      const pad = (hostEl?.clientWidth ?? 640) < 520 ? 14 : 24;
      map.fitBounds(MEMPAWAH_BOUNDS, { padding: pad, duration: 500 });
    }
  });

  onDestroy(() => {
    destroyed = true;
    handle?.cleanup();
    handle = null;
    layersReady = false;
  });
</script>

<div class="map-stage">
  {#if renderMode === "canvas2d" && desaFcState && kecFcState}
    <DtsenCanvasFallbackMap
      desaFc={desaFcState}
      kecFc={kecFcState}
      slsFc={activeSlsFc}
      {villages}
      {activeMetric}
      {selectedDesaCode}
      {selectedSlsId}
      {showSlsLayer}
      {onPickFeature}
      onHoverText={(t) => (hoveredText = t)}
    />
  {:else}
    <div bind:this={hostEl} class="map-canvas" role="application" aria-label="Peta sebaran Desil 1 Kabupaten Mempawah"></div>
  {/if}
  {#if status === "idle" || status === "loading"}
    <div class="map-overlay">Memuat peta vektor 67 desa &amp; 9 kecamatan Mempawah...</div>
  {:else if status === "error"}
    <div class="map-overlay is-err">{errorMsg}</div>
  {/if}
  {#if hoveredText}
    <div class="map-hover-pill">{hoveredText}</div>
  {/if}
  {#if renderMode === "canvas2d" && status === "ready"}
    <div class="map-offline-chip">Mode Peta Ringan (2D)</div>
  {:else if usingOfflineBase && status === "ready"}
    <div class="map-offline-chip">Mode Vektor Offline</div>
  {/if}
</div>

<style>
  .map-stage {
    position: relative; width: 100%; height: clamp(340px, 56vh, 540px);
    border-radius: 12px; overflow: hidden; border: 1px solid var(--border-rule); background: var(--bg-subtle);
  }
  .map-canvas { width: 100%; height: 100%; }
  .map-stage :global(.maplibregl-ctrl-group) { background: #ffffff; border: 1px solid rgba(15, 23, 42, 0.22); }
  .map-stage :global(.maplibregl-ctrl-group button) { width: 34px; height: 34px; }
  .map-overlay {
    position: absolute; inset: 0; display: grid; place-items: center; padding: 1rem;
    background: var(--bg-sheet); opacity: 0.94; font-size: 0.86rem; font-weight: 600; color: var(--ink-secondary); text-align: center;
  }
  .map-overlay.is-err { color: var(--status-err); }
  .map-hover-pill {
    position: absolute; left: 0.65rem; bottom: 0.65rem; max-width: calc(100% - 1.3rem);
    padding: 0.38rem 0.68rem; border-radius: 999px; pointer-events: none;
    background: rgba(15, 23, 42, 0.88); color: #fff; font-size: 0.78rem; font-weight: 600;
    box-shadow: 0 2px 8px rgba(15, 23, 42, 0.22);
  }
  .map-offline-chip {
    position: absolute; left: 0.65rem; top: 0.65rem; padding: 0.2rem 0.55rem;
    border-radius: 999px; background: rgba(15, 23, 42, 0.78); color: #fff; font-size: 0.72rem;
  }
</style>
