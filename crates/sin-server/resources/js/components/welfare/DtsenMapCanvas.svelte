<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import type { DtsenPriorityVillageRow } from "@/lib/welfare-live-types";
  import {
    MAPLIBRE_LOCALE_ID,
    MEMPAWAH_BOUNDS,
    MEMPAWAH_MAX_BOUNDS,
    OFFLINE_BLANK_STYLE,
    OPENFREEMAP_POSITRON_STYLE,
    type DtsenMapMetricId,
    type SlsFeatureInfo,
  } from "@/lib/dtsen-map-helpers";
  import {
    applyMetricStates,
    bindMempawahMapEvents,
    mountMempawahVectorLayers,
  } from "@/lib/dtsen-map-layers";

  interface Props {
    villages: DtsenPriorityVillageRow[];
    activeMetric: DtsenMapMetricId;
    selectedDesaCode: string | null;
    showSlsLayer: boolean;
    resetTrigger: number;
    onSelectVillage: (code: string) => void;
    onSelectSls: (sls: SlsFeatureInfo | null) => void;
    onSlsSummary: (summary: { count: number; kk: number; usaha: number } | null) => void;
  }

  let {
    villages,
    activeMetric,
    selectedDesaCode,
    showSlsLayer,
    resetTrigger,
    onSelectVillage,
    onSelectSls,
    onSlsSummary,
  }: Props = $props();

  let hostEl = $state<HTMLDivElement | null>(null);
  let status = $state<"idle" | "loading" | "ready" | "error">("idle");
  let errorMsg = $state<string | null>(null);
  let usingOfflineBase = $state(false);
  let hoveredText = $state<string | null>(null);

  let map: any = null;
  let layersReady = false;
  let lastSelectedId: string | null = null;
  const desaBboxes = new Map<string, [number, number, number, number]>();
  const slsCache = new Map<string, any>();

  const villageByCode = $derived(new Map(villages.map((v) => [v.bps_code, v])));

  async function syncSlsOverlay(code: string | null, visible: boolean) {
    if (!map || !layersReady) return;
    const src = map.getSource("sls-src");
    if (!src) return;
    if (!code || !visible) {
      src.setData({ type: "FeatureCollection", features: [] });
      onSelectSls(null);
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
    src.setData(fc);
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
      const [maplibreglMod, desaRes, kecRes] = await Promise.all([
        import("maplibre-gl"),
        fetch("/api/v1/geo/mempawah/desa"),
        fetch("/api/v1/geo/mempawah/kec"),
        import("maplibre-gl/dist/maplibre-gl.css"),
      ]);
      if (!desaRes.ok || !kecRes.ok) throw new Error("Gagal memuat GeoJSON Wilkerstat Mempawah");
      const [desaFc, kecFc] = await Promise.all([desaRes.json(), kecRes.json()]);

      for (const f of desaFc.features ?? []) {
        if (f.properties?.iddesa && Array.isArray(f.properties?.bbox)) {
          desaBboxes.set(f.properties.iddesa, f.properties.bbox);
        }
      }

      const maplibregl = maplibreglMod.default;
      let styleUrl: any = OPENFREEMAP_POSITRON_STYLE;
      try {
        const probe = await fetch(OPENFREEMAP_POSITRON_STYLE, {
          signal: AbortSignal.timeout(4000),
        });
        if (!probe.ok) throw new Error("style unavailable");
      } catch {
        styleUrl = OFFLINE_BLANK_STYLE;
        usingOfflineBase = true;
      }

      map = new maplibregl.Map({
        container: hostEl,
        style: styleUrl,
        bounds: MEMPAWAH_BOUNDS,
        fitBoundsOptions: { padding: 20 },
        maxBounds: MEMPAWAH_MAX_BOUNDS,
        minZoom: 8.4,
        maxZoom: 16.5,
        cooperativeGestures: true,
        dragRotate: false,
        pitchWithRotate: false,
        touchPitch: false,
        attributionControl: false,
        locale: MAPLIBRE_LOCALE_ID,
      });
      map.addControl(new maplibregl.NavigationControl({ showCompass: false }), "top-right");

      map.on("load", () => {
        mountMempawahVectorLayers(map, desaFc, kecFc, villages, activeMetric);
        layersReady = true;
        applyMetricStates(map, villages, activeMetric);
        if (selectedDesaCode) {
          map.setFeatureState({ source: "desa-src", id: selectedDesaCode }, { selected: true });
          lastSelectedId = selectedDesaCode;
          void syncSlsOverlay(selectedDesaCode, showSlsLayer);
        }
        status = "ready";
      });

      bindMempawahMapEvents(map, {
        getVillageByCode: (id) => villageByCode.get(id),
        onHoverText: (t) => (hoveredText = t),
        onSelectVillage,
        onSelectSls,
      });
    } catch (err) {
      status = "error";
      errorMsg = err instanceof Error ? err.message : "Gagal memuat peta interaktif";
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
    if (map && layersReady) applyMetricStates(map, villages, activeMetric);
  });

  $effect(() => {
    if (!map || !layersReady) return;
    if (lastSelectedId && lastSelectedId !== selectedDesaCode) {
      map.setFeatureState({ source: "desa-src", id: lastSelectedId }, { selected: false });
    }
    if (selectedDesaCode) {
      map.setFeatureState({ source: "desa-src", id: selectedDesaCode }, { selected: true });
      const bb = desaBboxes.get(selectedDesaCode);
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
    lastSelectedId = selectedDesaCode;
    void syncSlsOverlay(selectedDesaCode, showSlsLayer);
  });

  $effect(() => {
    if (resetTrigger > 0 && map && layersReady) {
      map.fitBounds(MEMPAWAH_BOUNDS, { padding: 20, duration: 500 });
    }
  });

  onDestroy(() => {
    if (map) {
      map.remove();
      map = null;
      layersReady = false;
    }
  });
</script>

<div class="map-stage">
  <div bind:this={hostEl} class="map-canvas" role="application" aria-label="Peta sebaran Desil 1 Kabupaten Mempawah"></div>
  {#if status === "idle" || status === "loading"}
    <div class="map-overlay">Memuat peta vektor 67 desa &amp; 9 kecamatan Mempawah...</div>
  {:else if status === "error"}
    <div class="map-overlay is-err">{errorMsg}</div>
  {/if}
  {#if hoveredText}
    <div class="map-hover-pill">{hoveredText}</div>
  {/if}
  {#if usingOfflineBase && status === "ready"}
    <div class="map-offline-chip">Mode Vektor Offline</div>
  {/if}
</div>

<style>
  .map-stage {
    position: relative; width: 100%; height: clamp(340px, 56vh, 540px);
    border-radius: 12px; overflow: hidden;
    border: 1px solid var(--border-rule);
    background: var(--bg-subtle);
  }
  .map-canvas { width: 100%; height: 100%; }
  .map-overlay {
    position: absolute; inset: 0; display: grid; place-items: center; padding: 1rem;
    background: var(--bg-sheet); opacity: 0.94; font-size: 0.86rem; font-weight: 600; color: var(--ink-secondary);
    text-align: center;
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
