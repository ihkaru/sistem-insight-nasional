<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import type { DtsenPriorityVillageRow } from "@/lib/welfare-live-types";
  import {
    MEMPAWAH_BOUNDS,
    computeColorScale,
    getMetricValue,
    resolveColorForValue,
    type DtsenMapMetricId,
    type SlsFeatureInfo,
  } from "@/lib/dtsen-map-helpers";

  interface Props {
    desaFc: any;
    kecFc: any;
    slsFc: any | null;
    villages: DtsenPriorityVillageRow[];
    activeMetric: DtsenMapMetricId;
    selectedDesaCode: string | null;
    selectedSlsId: string | null;
    showSlsLayer: boolean;
    onPickFeature: (desaCode: string, sls: SlsFeatureInfo | null) => void;
    onHoverText: (text: string | null) => void;
  }

  let {
    desaFc,
    kecFc,
    slsFc,
    villages,
    activeMetric,
    selectedDesaCode,
    selectedSlsId,
    showSlsLayer,
    onPickFeature,
    onHoverText,
  }: Props = $props();

  let canvasEl = $state<HTMLCanvasElement | null>(null);
  let width = $state(640);
  let height = $state(420);
  let hoveredDesaId = $state<string | null>(null);
  let resizeObs: ResizeObserver | null = null;

  const villageByCode = $derived(new Map(villages.map((v) => [v.bps_code, v])));
  const scale = $derived(computeColorScale(villages, activeMetric));

  const activeBbox = $derived.by((): [number, number, number, number] => {
    if (selectedDesaCode) {
      const f = (desaFc?.features ?? []).find(
        (feat: any) => String(feat.properties?.iddesa ?? feat.id ?? "") === selectedDesaCode
      );
      if (Array.isArray(f?.properties?.bbox) && f.properties.bbox.length === 4) {
        const [x0, y0, x1, y1] = f.properties.bbox;
        const padX = Math.max((x1 - x0) * 0.16, 0.008);
        const padY = Math.max((y1 - y0) * 0.16, 0.008);
        return [x0 - padX, y0 - padY, x1 + padX, y1 + padY];
      }
    }
    return [MEMPAWAH_BOUNDS[0][0], MEMPAWAH_BOUNDS[0][1], MEMPAWAH_BOUNDS[1][0], MEMPAWAH_BOUNDS[1][1]];
  });

  interface HitItem {
    id: string;
    path: Path2D;
    sls?: SlsFeatureInfo;
  }
  let desaHits: HitItem[] = [];
  let slsHits: HitItem[] = [];

  function buildPath2D(geom: any, bbox: [number, number, number, number], w: number, h: number): Path2D {
    const p = new Path2D();
    if (!geom) return p;
    const [x0, y0, x1, y1] = bbox;
    const dx = Math.max(1e-6, x1 - x0);
    const dy = Math.max(1e-6, y1 - y0);
    const s = Math.min((w - 24) / dx, (h - 24) / dy);
    const ox = (w - dx * s) / 2;
    const oy = (h - dy * s) / 2;
    const traceRing = (ring: number[][]) => {
      for (let i = 0; i < ring.length; i++) {
        const px = ox + (ring[i][0] - x0) * s;
        const py = oy + (y1 - ring[i][1]) * s;
        if (i === 0) p.moveTo(px, py);
        else p.lineTo(px, py);
      }
      p.closePath();
    };
    if (geom.type === "Polygon") {
      for (const r of geom.coordinates ?? []) traceRing(r);
    } else if (geom.type === "MultiPolygon") {
      for (const poly of geom.coordinates ?? []) {
        for (const r of poly) traceRing(r);
      }
    }
    return p;
  }

  function render() {
    if (!canvasEl || width <= 0 || height <= 0) return;
    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    canvasEl.width = Math.round(width * dpr);
    canvasEl.height = Math.round(height * dpr);
    const ctx = canvasEl.getContext("2d");
    if (!ctx) return;

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    const isDark = document.documentElement.getAttribute("data-theme") === "dark";
    ctx.fillStyle = isDark ? "#0f172a" : "#eef2f5";
    ctx.fillRect(0, 0, width, height);

    desaHits = [];
    for (const f of desaFc?.features ?? []) {
      const id = String(f.properties?.iddesa ?? f.id ?? "");
      const row = villageByCode.get(id);
      const val = getMetricValue(row, activeMetric);
      const path = buildPath2D(f.geometry, activeBbox, width, height);
      desaHits.push({ id, path });
      ctx.fillStyle = resolveColorForValue(val, activeMetric, scale.stops);
      ctx.globalAlpha = selectedDesaCode === id ? 0.92 : hoveredDesaId === id ? 0.88 : 0.76;
      ctx.fill(path);
      ctx.globalAlpha = 1;
      ctx.strokeStyle = selectedDesaCode === id ? "#0f172a" : "#ffffff";
      ctx.lineWidth = selectedDesaCode === id ? 2.2 : 0.9;
      ctx.stroke(path);
    }

    ctx.strokeStyle = "#334155";
    ctx.lineWidth = 1.4;
    ctx.globalAlpha = 0.72;
    for (const f of kecFc?.features ?? []) {
      ctx.stroke(buildPath2D(f.geometry, activeBbox, width, height));
    }
    ctx.globalAlpha = 1;

    slsHits = [];
    if (showSlsLayer && selectedDesaCode && slsFc?.features) {
      for (const f of slsFc.features) {
        const info: SlsFeatureInfo = {
          idsubsls: String(f.properties?.idsubsls ?? f.id ?? ""),
          nmsls: String(f.properties?.nmsls || f.properties?.idsls || "SLS"),
          nmdesa: String(f.properties?.nmdesa || ""),
          nmkec: String(f.properties?.nmkec || ""),
          kk: Number(f.properties?.kk ?? 0),
          btt: Number(f.properties?.btt ?? 0),
          usaha: Number(f.properties?.usaha ?? 0),
        };
        const path = buildPath2D(f.geometry, activeBbox, width, height);
        slsHits.push({ id: info.idsubsls, path, sls: info });
        const sel = selectedSlsId === info.idsubsls;
        ctx.fillStyle = sel ? "#0369a1" : "#0284c7";
        ctx.globalAlpha = sel ? 0.42 : 0.14;
        ctx.fill(path);
        ctx.globalAlpha = 1;
        ctx.strokeStyle = sel ? "#0c4a6e" : "#0369a1";
        ctx.lineWidth = sel ? 2 : 1.1;
        ctx.setLineDash([4, 3]);
        ctx.stroke(path);
        ctx.setLineDash([]);
      }
    }
  }

  function hitTest(ev: PointerEvent) {
    if (!canvasEl) return { desaId: null as string | null, sls: null as SlsFeatureInfo | null };
    const rect = canvasEl.getBoundingClientRect();
    const dpr = canvasEl.width / Math.max(1, rect.width);
    const x = (ev.clientX - rect.left) * dpr;
    const y = (ev.clientY - rect.top) * dpr;
    const ctx = canvasEl.getContext("2d");
    if (!ctx) return { desaId: null, sls: null };
    let sls: SlsFeatureInfo | null = null;
    for (let i = slsHits.length - 1; i >= 0; i--) {
      if (ctx.isPointInPath(slsHits[i].path, x, y)) {
        sls = slsHits[i].sls ?? null;
        break;
      }
    }
    let desaId: string | null = null;
    for (let i = desaHits.length - 1; i >= 0; i--) {
      if (ctx.isPointInPath(desaHits[i].path, x, y)) {
        desaId = desaHits[i].id;
        break;
      }
    }
    return { desaId, sls };
  }

  onMount(() => {
    if (!canvasEl) return;
    width = canvasEl.clientWidth || 640;
    height = canvasEl.clientHeight || 420;
    if (typeof ResizeObserver !== "undefined") {
      resizeObs = new ResizeObserver(() => {
        if (!canvasEl) return;
        width = canvasEl.clientWidth || 640;
        height = canvasEl.clientHeight || 420;
      });
      resizeObs.observe(canvasEl);
    }
  });

  $effect(() => {
    void desaFc;
    void kecFc;
    void slsFc;
    void activeMetric;
    void selectedDesaCode;
    void selectedSlsId;
    void showSlsLayer;
    void hoveredDesaId;
    void width;
    void height;
    render();
  });

  onDestroy(() => resizeObs?.disconnect());
</script>

<canvas
  bind:this={canvasEl}
  class="fallback-canvas-map"
  aria-label="Peta kanvas interaktif 67 desa Desil 1 Kabupaten Mempawah"
  onpointermove={(ev) => {
    const { desaId, sls } = hitTest(ev);
    hoveredDesaId = desaId;
    if (sls) {
      onHoverText(`${sls.nmsls} · ${sls.kk.toLocaleString("id-ID")} KK · ${sls.usaha.toLocaleString("id-ID")} usaha (Wilkerstat 2026)`);
    } else if (desaId) {
      const row = villageByCode.get(desaId);
      onHoverText(row ? `${row.desa} (${row.kecamatan}) · ${row.keluarga.toLocaleString("id-ID")} KK Desil 1` : desaId);
    } else {
      onHoverText(null);
    }
  }}
  onpointerleave={() => {
    hoveredDesaId = null;
    onHoverText(null);
  }}
  onclick={(ev) => {
    const { desaId, sls } = hitTest(ev as unknown as PointerEvent);
    if (sls) {
      onHoverText(`${sls.nmsls} · ${sls.kk.toLocaleString("id-ID")} KK · ${sls.usaha.toLocaleString("id-ID")} usaha (Wilkerstat 2026)`);
    } else if (desaId) {
      const row = villageByCode.get(desaId);
      onHoverText(row ? `${row.desa} (${row.kecamatan}) · ${row.keluarga.toLocaleString("id-ID")} KK Desil 1` : desaId);
    }
    if (desaId) onPickFeature(desaId, sls);
  }}
></canvas>

<style>
  .fallback-canvas-map { width: 100%; height: 100%; display: block; cursor: pointer; }
</style>
