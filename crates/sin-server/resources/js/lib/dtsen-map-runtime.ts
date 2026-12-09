import type { DtsenPriorityVillageRow } from "./welfare-live-types";
import {
  MAPLIBRE_LOCALE_ID,
  MEMPAWAH_BOUNDS,
  MEMPAWAH_MAX_BOUNDS,
  OPENFREEMAP_POSITRON_STYLE,
  getOfflineBaseStyle,
  type DtsenMapMetricId,
  type SlsFeatureInfo,
} from "./dtsen-map-helpers";
import {
  applyMetricStates,
  bindMempawahMapEvents,
  mountMempawahVectorLayers,
} from "./dtsen-map-layers";

export interface MempawahGeoPayload {
  desaFc: any;
  kecFc: any;
  desaBboxes: Map<string, [number, number, number, number]>;
}

export async function fetchMempawahBaseGeo(): Promise<MempawahGeoPayload> {
  const [desaRes, kecRes] = await Promise.all([
    fetch("/api/v1/geo/mempawah/desa"),
    fetch("/api/v1/geo/mempawah/kec"),
  ]);
  if (!desaRes.ok || !kecRes.ok) {
    throw new Error("Gagal memuat GeoJSON Wilkerstat Mempawah");
  }
  const [desaFc, kecFc] = await Promise.all([desaRes.json(), kecRes.json()]);
  const desaBboxes = new Map<string, [number, number, number, number]>();
  for (const f of desaFc.features ?? []) {
    if (f.properties?.iddesa && Array.isArray(f.properties?.bbox)) {
      desaBboxes.set(f.properties.iddesa, f.properties.bbox);
    }
  }
  return { desaFc, kecFc, desaBboxes };
}

export interface BootMapLibreParams {
  container: HTMLDivElement;
  desaFc: any;
  kecFc: any;
  getVillages: () => DtsenPriorityVillageRow[];
  getActiveMetric: () => DtsenMapMetricId;
  getVillageByCode: (id: string) => DtsenPriorityVillageRow | undefined;
  isDestroyed: () => boolean;
  onLayersReady: (map: any, usingOfflineBase: boolean) => void;
  onWebGLContextLost: () => void;
  onHoverText: (text: string | null) => void;
  onPickFeature: (desaCode: string, sls: SlsFeatureInfo | null) => void;
}

export interface BootMapLibreHandle {
  map: any;
  cleanup: () => void;
}

export async function bootMapLibreInstance(
  params: BootMapLibreParams
): Promise<BootMapLibreHandle | null> {
  const [maplibreglMod, workerUrlMod] = await Promise.all([
    import("maplibre-gl"),
    import("maplibre-gl/dist/maplibre-gl-worker.mjs?worker&url"),
    import("maplibre-gl/dist/maplibre-gl.css"),
  ]);
  if (params.isDestroyed()) return null;

  const MapLibreMap = maplibreglMod.Map;
  const NavigationControl = maplibreglMod.NavigationControl;
  if (typeof maplibreglMod.setWorkerUrl === "function" && workerUrlMod?.default) {
    maplibreglMod.setWorkerUrl(workerUrlMod.default);
  }

  const isDark = document.documentElement.getAttribute("data-theme") === "dark";
  let usingOffline = false;
  let styleSpec: any = OPENFREEMAP_POSITRON_STYLE;
  try {
    const probe = await fetch(OPENFREEMAP_POSITRON_STYLE, {
      signal: AbortSignal.timeout(4000),
    });
    if (!probe.ok) throw new Error("style unavailable");
  } catch {
    styleSpec = getOfflineBaseStyle(isDark);
    usingOffline = true;
  }
  if (params.isDestroyed()) return null;

  const pad = params.container.clientWidth < 520 ? 14 : 24;
  const map = new MapLibreMap({
    container: params.container,
    style: styleSpec,
    bounds: MEMPAWAH_BOUNDS,
    fitBoundsOptions: { padding: pad },
    maxBounds: MEMPAWAH_MAX_BOUNDS,
    minZoom: 7.0,
    maxZoom: 16.5,
    cooperativeGestures: true,
    dragRotate: false,
    pitchWithRotate: false,
    touchPitch: false,
    attributionControl: false,
    locale: MAPLIBRE_LOCALE_ID,
  });
  map.addControl(new NavigationControl({ showCompass: false }), "top-right");

  let readyOnce = false;
  let fallbackTimer: ReturnType<typeof setTimeout> | null = null;
  let contextLostTimer: ReturnType<typeof setTimeout> | null = null;

  const triggerContextFallback = () => {
    if (params.isDestroyed() || contextLostTimer) return;
    contextLostTimer = setTimeout(() => {
      contextLostTimer = null;
      if (!params.isDestroyed()) params.onWebGLContextLost();
    }, 900);
  };
  const clearContextFallback = () => {
    if (contextLostTimer) {
      clearTimeout(contextLostTimer);
      contextLostTimer = null;
    }
  };

  map.on("webglcontextlost", triggerContextFallback);
  map.on("webglcontextrestored", clearContextFallback);

  const switchToOffline = () => {
    if (params.isDestroyed() || usingOffline) return;
    usingOffline = true;
    readyOnce = false;
    map.setStyle(getOfflineBaseStyle(isDark));
  };

  map.on("style.load", () => {
    if (params.isDestroyed()) return;
    if (fallbackTimer) {
      clearTimeout(fallbackTimer);
      fallbackTimer = null;
    }
    const villages = params.getVillages();
    const metric = params.getActiveMetric();
    mountMempawahVectorLayers(map, params.desaFc, params.kecFc, villages, metric);
    applyMetricStates(map, villages, metric);
    readyOnce = true;
    params.onLayersReady(map, usingOffline);
  });

  map.on("error", () => {
    if (!readyOnce && !usingOffline) {
      switchToOffline();
    }
  });

  if (!usingOffline) {
    fallbackTimer = setTimeout(() => {
      if (!readyOnce) switchToOffline();
    }, 5000);
  }

  bindMempawahMapEvents(map, {
    getVillageByCode: params.getVillageByCode,
    onHoverText: params.onHoverText,
    onPickFeature: params.onPickFeature,
  });

  let resizeObs: ResizeObserver | null = null;
  if (typeof ResizeObserver !== "undefined") {
    resizeObs = new ResizeObserver(() => {
      if (!params.isDestroyed()) map.resize();
    });
    resizeObs.observe(params.container);
  }

  return {
    map,
    cleanup: () => {
      if (fallbackTimer) clearTimeout(fallbackTimer);
      clearContextFallback();
      resizeObs?.disconnect();
      map.remove();
    },
  };
}
