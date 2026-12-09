import type { DtsenPriorityVillageRow } from "./welfare-live-types";

export type DtsenMapMetricId =
  | "keluarga"
  | "rate_pct"
  | "prioritas"
  | "belum_program"
  | "rtlh"
  | "belum_pangan";

export interface DtsenMapMetricMeta {
  id: DtsenMapMetricId;
  shortLabel: string;
  label: string;
  unit: string;
  description: string;
}

export interface SlsFeatureInfo {
  idsubsls: string;
  nmsls: string;
  nmdesa: string;
  nmkec: string;
  kk: number;
  btt: number;
  usaha: number;
}

export interface LegendBin {
  color: string;
  label: string;
}

export const MEMPAWAH_BOUNDS: [[number, number], [number, number]] = [
  [108.59, -0.01],
  [109.39, 0.7],
];

export const MEMPAWAH_MAX_BOUNDS: [[number, number], [number, number]] = [
  [108.05, -0.55],
  [109.9, 1.25],
];

export const OPENFREEMAP_POSITRON_STYLE =
  "https://tiles.openfreemap.org/styles/positron";

export function getOfflineBaseStyle(dark = false) {
  return {
    version: 8 as const,
    name: "Mempawah Offline Vector Base",
    sources: {},
    layers: [
      {
        id: "offline-bg",
        type: "background" as const,
        paint: { "background-color": dark ? "#0f172a" : "#eef2f5" },
      },
    ],
  };
}

export const OFFLINE_BLANK_STYLE = getOfflineBaseStyle(false);

export function isWebGL2Supported(): boolean {
  if (typeof document === "undefined") return false;
  try {
    const canvas = document.createElement("canvas");
    const gl = canvas.getContext("webgl2", { failIfMajorPerformanceCaveat: false });
    if (!gl) return false;
    gl.getExtension("WEBGL_lose_context")?.loseContext();
    return true;
  } catch {
    return false;
  }
}

export const MAPLIBRE_LOCALE_ID: Record<string, string> = {
  "CooperativeGesturesHandler.WindowsHelpText":
    "Tekan Ctrl + gulir untuk memperbesar peta",
  "CooperativeGesturesHandler.MacHelpText":
    "Tekan ⌘ + gulir untuk memperbesar peta",
  "CooperativeGesturesHandler.MobileHelpText":
    "Gunakan 2 jari untuk menggeser atau memperbesar peta",
  "NavigationControl.ZoomIn": "Perbesar peta",
  "NavigationControl.ZoomOut": "Perkecil peta",
  "NavigationControl.ResetBearing": "Reset arah utara",
};

export const DTSEN_MAP_METRICS: DtsenMapMetricMeta[] = [
  {
    id: "rate_pct",
    shortLabel: "Konsentrasi % KK",
    label: "Konsentrasi Desil 1 (% dari Total KK Wilkerstat)",
    unit: "%",
    description:
      "Proporsi keluarga Desil 1 (DTSEN) dibagi seluruh KK desa (Wilkerstat BPS 2026).",
  },
  {
    id: "keluarga",
    shortLabel: "Jumlah KK Desil 1",
    label: "Jumlah Keluarga Desil 1 (KK)",
    unit: "KK",
    description: "Total keluarga Desil 1 di tiap desa/kelurahan.",
  },
  {
    id: "prioritas",
    shortLabel: "Prioritas 1–4",
    label: "Peringkat Prioritas Wilayah (DTSEN)",
    unit: "",
    description:
      "Klasifikasi Prioritas 1 (tertinggi) hingga Prioritas 4 dari Kemenko PM.",
  },
  {
    id: "belum_program",
    shortLabel: "0 Program",
    label: "Keluarga Belum Terima Program (0 Program)",
    unit: "KK",
    description: "Keluarga Desil 1 yang belum tersentuh satu pun bantuan sosial.",
  },
  {
    id: "rtlh",
    shortLabel: "RTLH",
    label: "Rumah Kurang Layak Huni (RTLH)",
    unit: "KK",
    description: "Keluarga Desil 1 yang tinggal di rumah kurang layak huni.",
  },
  {
    id: "belum_pangan",
    shortLabel: "Belum Pangan",
    label: "Belum Terima Bantuan Pangan",
    unit: "KK",
    description: "Keluarga Desil 1 yang belum menerima bantuan pangan.",
  },
];

// Colorblind-safe ColorBrewer 5-step sequential YlOrRd ramp (WCAG friendly on light Positron base)
export const SEQ_COLORS = ["#fef0d9", "#fdcc8a", "#fc8d59", "#e34a33", "#b30000"];
export const PRIO_COLORS: Record<number, string> = {
  1: "#b30000",
  2: "#e34a33",
  3: "#fdcc8a",
  4: "#fef0d9",
};

export function parsePrioritasNum(raw: string): number {
  const m = raw.match(/[1-4]/);
  return m ? Number(m[0]) : 4;
}

export function getMetricValue(
  row: DtsenPriorityVillageRow | undefined,
  metric: DtsenMapMetricId
): number | null {
  if (!row) return null;
  switch (metric) {
    case "keluarga":
      return row.keluarga;
    case "rate_pct":
      return row.desil1_rate_pct ?? null;
    case "prioritas":
      return parsePrioritasNum(row.prioritas);
    case "belum_program":
      return row.belum_program;
    case "rtlh":
      return row.rtlh;
    case "belum_pangan":
      return row.belum_pangan ?? 0;
  }
}

export function formatMetricValue(
  val: number | null,
  metric: DtsenMapMetricId
): string {
  if (val === null || Number.isNaN(val)) return "-";
  if (metric === "prioritas") return `Prioritas ${Math.round(val)}`;
  if (metric === "rate_pct") return `${val.toFixed(1).replace(".", ",")}%`;
  return `${Math.round(val).toLocaleString("id-ID")} KK`;
}

export function computeColorScale(
  villages: DtsenPriorityVillageRow[],
  metric: DtsenMapMetricId
): { stops: [number, string][]; legend: LegendBin[] } {
  if (metric === "prioritas") {
    return {
      stops: [
        [1, PRIO_COLORS[1]],
        [2, PRIO_COLORS[2]],
        [3, PRIO_COLORS[3]],
        [4, PRIO_COLORS[4]],
      ],
      legend: [
        { color: PRIO_COLORS[1], label: "Prioritas 1" },
        { color: PRIO_COLORS[2], label: "Prioritas 2" },
        { color: PRIO_COLORS[3], label: "Prioritas 3" },
        { color: PRIO_COLORS[4], label: "Prioritas 4" },
      ],
    };
  }

  const vals = villages
    .map((v) => getMetricValue(v, metric))
    .filter((n): n is number => n !== null && Number.isFinite(n))
    .sort((a, b) => a - b);

  if (vals.length === 0) {
    return {
      stops: [
        [0, SEQ_COLORS[0]],
        [1, SEQ_COLORS[1]],
      ],
      legend: [],
    };
  }
  const q = (p: number) => vals[Math.min(vals.length - 1, Math.floor(p * (vals.length - 1)))];
  const rawBreaks = [q(0.05), q(0.3), q(0.55), q(0.8), q(0.96)];
  const step = metric === "rate_pct" ? 0.1 : 1;
  const stops: [number, string][] = [];
  for (let i = 0; i < rawBreaks.length; i++) {
    const prev = stops.length > 0 ? stops[stops.length - 1][0] : Number.NEGATIVE_INFINITY;
    const raw = Number(rawBreaks[i].toFixed(2));
    const val = raw <= prev ? Number((prev + step).toFixed(2)) : raw;
    stops.push([val, SEQ_COLORS[i]]);
  }
  const fmt = (n: number) =>
    metric === "rate_pct" ? `${n.toFixed(1).replace(".", ",")}%` : Math.round(n).toLocaleString("id-ID");

  const legend: LegendBin[] = stops.map((s, idx) => ({
    color: s[1],
    label:
      idx === 0
        ? `≤ ${fmt(s[0])}`
        : idx === stops.length - 1
          ? `≥ ${fmt(s[0])}`
          : fmt(s[0]),
  }));
  return { stops, legend };
}

export function resolveColorForValue(
  val: number | null,
  metric: DtsenMapMetricId,
  stops: [number, string][]
): string {
  if (val === null || !Number.isFinite(val)) return "#dce3ea";
  if (metric === "prioritas") return PRIO_COLORS[Math.round(val)] ?? "#dce3ea";
  if (stops.length === 0) return SEQ_COLORS[0];
  for (let i = stops.length - 1; i >= 0; i--) {
    if (val >= stops[i][0]) return stops[i][1];
  }
  return stops[0][1];
}

export function buildFillExpression(
  metric: DtsenMapMetricId,
  stops: [number, string][]
): unknown[] {
  const numVal = ["to-number", ["feature-state", "metricVal"], -1];
  if (metric === "prioritas") {
    return [
      "case",
      ["==", ["feature-state", "metricVal"], null],
      "#dce3ea",
      [
        "match",
        numVal,
        1,
        PRIO_COLORS[1],
        2,
        PRIO_COLORS[2],
        3,
        PRIO_COLORS[3],
        4,
        PRIO_COLORS[4],
        "#dce3ea",
      ],
    ];
  }
  const safeStops: [number, string][] =
    stops.length >= 2
      ? stops
      : [
          [stops[0]?.[0] ?? 0, stops[0]?.[1] ?? SEQ_COLORS[0]],
          [(stops[0]?.[0] ?? 0) + 1, SEQ_COLORS[1]],
        ];
  const interp: unknown[] = ["interpolate", ["linear"], numVal];
  for (const [val, color] of safeStops) {
    interp.push(val, color);
  }
  return ["case", ["==", ["feature-state", "metricVal"], null], "#dce3ea", interp];
}
